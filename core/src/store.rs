//! Local memory: one SQLite file, versioned migrations, full export and wipe.
//!
//! The app owns the learner's data. Nothing here talks to a network.

use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension, Row, TransactionBehavior, params};
use serde_json::{Map, Value, json};
use thiserror::Error;

use crate::schedule::Memory;

/// How long SQLite waits for a busy database before returning `SQLITE_BUSY`.
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// Current schema version (SQLite `user_version`).
pub const SCHEMA_VERSION: i64 = 1;

const MIGRATIONS: &[&str] = &[
    // v1: the whole tutor schema.
    r#"
CREATE TABLE topics (
    id         INTEGER PRIMARY KEY,
    name       TEXT NOT NULL UNIQUE,
    created_at INTEGER NOT NULL
);

CREATE TABLE concepts (
    id             INTEGER PRIMARY KEY,
    topic_id       INTEGER NOT NULL REFERENCES topics(id) ON DELETE CASCADE,
    name           TEXT NOT NULL,
    mastery        REAL NOT NULL DEFAULT 0.0,
    state          TEXT NOT NULL DEFAULT 'new',
    stability      REAL,
    difficulty     REAL,
    stability_fast REAL,
    due_at         INTEGER,
    last_review_at INTEGER,
    UNIQUE (topic_id, name)
);

CREATE TABLE concept_prerequisites (
    concept_id      INTEGER NOT NULL REFERENCES concepts(id) ON DELETE CASCADE,
    prerequisite_id INTEGER NOT NULL REFERENCES concepts(id) ON DELETE CASCADE,
    PRIMARY KEY (concept_id, prerequisite_id),
    CHECK (concept_id <> prerequisite_id)
);

CREATE TABLE items (
    id              INTEGER PRIMARY KEY,
    concept_id      INTEGER NOT NULL REFERENCES concepts(id) ON DELETE CASCADE,
    question        TEXT NOT NULL,
    expected_answer TEXT NOT NULL,
    kind            TEXT NOT NULL,
    created_at      INTEGER NOT NULL
);

CREATE TABLE sessions (
    id          INTEGER PRIMARY KEY,
    started_at  INTEGER NOT NULL,
    ended_at    INTEGER,
    topic_id    INTEGER REFERENCES topics(id) ON DELETE SET NULL,
    goal        TEXT NOT NULL DEFAULT '',
    resume_note TEXT NOT NULL DEFAULT ''
);

CREATE TABLE attempts (
    id          INTEGER PRIMARY KEY,
    item_id     INTEGER NOT NULL REFERENCES items(id) ON DELETE CASCADE,
    session_id  INTEGER REFERENCES sessions(id) ON DELETE SET NULL,
    answer      TEXT NOT NULL,
    correct     INTEGER NOT NULL CHECK (correct IN (0, 1)),
    confidence  INTEGER NOT NULL CHECK (confidence BETWEEN 1 AND 4),
    hints_used  INTEGER NOT NULL DEFAULT 0,
    latency_ms  INTEGER NOT NULL,
    created_at  INTEGER NOT NULL
);

CREATE TABLE assessments (
    id         INTEGER PRIMARY KEY,
    session_id INTEGER REFERENCES sessions(id) ON DELETE SET NULL,
    kind       TEXT NOT NULL CHECK (kind IN ('pre', 'post', 'delayed')),
    score      REAL NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE INDEX items_by_concept ON items(concept_id);
CREATE INDEX attempts_by_item ON attempts(item_id);
CREATE INDEX concepts_by_due ON concepts(due_at);
"#,
];

/// Tables added without a new schema version: they change nothing older builds
/// read, so those builds can still open the file, and deleting a topic there
/// still removes its rows.
const ADDITIONS: &str = "
CREATE TABLE IF NOT EXISTS materials (
    topic_id INTEGER PRIMARY KEY REFERENCES topics(id) ON DELETE CASCADE,
    text     TEXT NOT NULL
);
";

const TABLE_NAMES: &[&str] = &[
    "topics",
    "concepts",
    "concept_prerequisites",
    "items",
    "sessions",
    "attempts",
    "assessments",
    "materials",
];

/// Assessment timing around a learning unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssessmentKind {
    Pre,
    Post,
    Delayed,
}

impl AssessmentKind {
    pub fn as_str(self) -> &'static str {
        match self {
            AssessmentKind::Pre => "pre",
            AssessmentKind::Post => "post",
            AssessmentKind::Delayed => "delayed",
        }
    }
}

/// A concept of a topic and whether it was ever answered without help.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConceptLight {
    pub id: i64,
    pub name: String,
    pub due_at: Option<i64>,
    /// The first attempt that was right with no hints.
    pub lit_by: Option<i64>,
}

/// One answer recorded against an item.
#[derive(Debug, Clone, PartialEq)]
pub struct NewAttempt {
    pub item_id: i64,
    pub session_id: Option<i64>,
    pub answer: String,
    pub correct: bool,
    /// 1 (forgot) to 4 (effortless).
    pub confidence: u8,
    pub hints_used: u32,
    pub latency_ms: i64,
    pub created_at: i64,
}

/// A due item with the question text needed to present it.
#[derive(Debug, Clone, PartialEq)]
pub struct DueItem {
    pub item_id: i64,
    pub concept_id: i64,
    pub question: String,
    pub expected_answer: String,
    pub kind: String,
    pub due_at: i64,
}

/// Handle to the local database.
#[derive(Debug)]
pub struct Store {
    conn: Connection,
}

impl Store {
    /// Open (or create) the database at `path` and run migrations.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        let conn = Connection::open(path)?;
        Self::from_connection(conn)
    }

    /// An empty in-memory database, migrated. Useful for tests and previews.
    pub fn open_in_memory() -> Result<Self, StoreError> {
        let conn = Connection::open_in_memory()?;
        Self::from_connection(conn)
    }

    fn from_connection(conn: Connection) -> Result<Self, StoreError> {
        conn.busy_timeout(BUSY_TIMEOUT)?;
        // Deleted text is overwritten, so a removed material does not stay
        // readable in the file.
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA secure_delete = ON;")?;
        migrate(&conn)?;
        conn.execute_batch(ADDITIONS)?;
        Ok(Store { conn })
    }

    /// Schema version stored in the file.
    pub fn schema_version(&self) -> Result<i64, StoreError> {
        Ok(self
            .conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))?)
    }

    pub fn create_topic(&self, name: &str, created_at: i64) -> Result<i64, StoreError> {
        self.conn.execute(
            "INSERT INTO topics (name, created_at) VALUES (?1, ?2)",
            params![name, created_at],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn create_concept(&self, topic_id: i64, name: &str) -> Result<i64, StoreError> {
        self.conn.execute(
            "INSERT INTO concepts (topic_id, name) VALUES (?1, ?2)",
            params![topic_id, name],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Record that `concept_id` requires `prerequisite_id` first.
    pub fn add_prerequisite(
        &self,
        concept_id: i64,
        prerequisite_id: i64,
    ) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO concept_prerequisites (concept_id, prerequisite_id) VALUES (?1, ?2)",
            params![concept_id, prerequisite_id],
        )?;
        Ok(())
    }

    /// Direct prerequisites of a concept.
    pub fn prerequisites_of(&self, concept_id: i64) -> Result<Vec<i64>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT prerequisite_id FROM concept_prerequisites WHERE concept_id = ?1 ORDER BY prerequisite_id",
        )?;
        let ids = stmt
            .query_map([concept_id], |row| row.get(0))?
            .collect::<Result<Vec<i64>, _>>()?;
        Ok(ids)
    }

    /// Update a concept's mastery state after a review.
    pub fn set_mastery(
        &self,
        concept_id: i64,
        mastery: f64,
        state: &str,
        due_at: Option<i64>,
        last_review_at: Option<i64>,
    ) -> Result<(), StoreError> {
        self.conn.execute(
            "UPDATE concepts SET mastery = ?2, state = ?3, due_at = ?4, last_review_at = ?5 WHERE id = ?1",
            params![concept_id, mastery, state, due_at, last_review_at],
        )?;
        Ok(())
    }

    pub fn create_item(
        &self,
        concept_id: i64,
        question: &str,
        expected_answer: &str,
        kind: &str,
        created_at: i64,
    ) -> Result<i64, StoreError> {
        self.conn.execute(
            "INSERT INTO items (concept_id, question, expected_answer, kind, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![concept_id, question, expected_answer, kind, created_at],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn start_session(&self, started_at: i64, goal: &str) -> Result<i64, StoreError> {
        self.conn.execute(
            "INSERT INTO sessions (started_at, goal) VALUES (?1, ?2)",
            params![started_at, goal],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// End a session, keeping a note for next time.
    pub fn end_session(
        &self,
        session_id: i64,
        ended_at: i64,
        resume_note: &str,
    ) -> Result<(), StoreError> {
        self.conn.execute(
            "UPDATE sessions SET ended_at = ?2, resume_note = ?3 WHERE id = ?1",
            params![session_id, ended_at, resume_note],
        )?;
        Ok(())
    }

    /// Record an answer without scheduling a review. To schedule one as well,
    /// use [`Store::record_attempt_with_memory`].
    pub fn record_attempt(&self, attempt: &NewAttempt) -> Result<i64, StoreError> {
        self.conn.execute(
            "INSERT INTO attempts (item_id, session_id, answer, correct, confidence, hints_used, latency_ms, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                attempt.item_id,
                attempt.session_id,
                attempt.answer,
                attempt.correct,
                attempt.confidence,
                attempt.hints_used,
                attempt.latency_ms,
                attempt.created_at,
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Record one answer together with the resulting FSRS memory state in a
    /// single transaction, so an attempt and its schedule never diverge.
    ///
    /// Updates the reviewed item's concept: memory values, `state`, `due_at`
    /// and `last_review_at`.
    pub fn record_attempt_with_memory(
        &self,
        attempt: &NewAttempt,
        memory: &Memory,
        state: &str,
        due_at: i64,
        last_review_at: i64,
    ) -> Result<i64, StoreError> {
        let tx = rusqlite::Transaction::new_unchecked(&self.conn, TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO attempts (item_id, session_id, answer, correct, confidence, hints_used, latency_ms, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                attempt.item_id,
                attempt.session_id,
                attempt.answer,
                attempt.correct,
                attempt.confidence,
                attempt.hints_used,
                attempt.latency_ms,
                attempt.created_at,
            ],
        )?;
        let attempt_id = tx.last_insert_rowid();
        let updated = tx.execute(
            "UPDATE concepts
             SET stability = ?2, difficulty = ?3, stability_fast = ?4,
                 state = ?5, due_at = ?6, last_review_at = ?7
             WHERE id = (SELECT concept_id FROM items WHERE id = ?1)",
            params![
                attempt.item_id,
                memory.stability,
                memory.difficulty,
                memory.stability_fast,
                state,
                due_at,
                last_review_at,
            ],
        )?;
        if updated != 1 {
            return Err(StoreError::NotFound("concept for item"));
        }
        tx.commit()?;
        Ok(attempt_id)
    }

    /// Stored FSRS memory state of a concept, if it has been reviewed.
    pub fn concept_memory(&self, concept_id: i64) -> Result<Option<Memory>, StoreError> {
        let row = self
            .conn
            .query_row(
                "SELECT stability, difficulty, stability_fast FROM concepts WHERE id = ?1",
                [concept_id],
                |row| {
                    Ok((
                        row.get::<_, Option<f64>>(0)?,
                        row.get::<_, Option<f64>>(1)?,
                        row.get::<_, Option<f64>>(2)?,
                    ))
                },
            )
            .optional()?;
        Ok(match row {
            Some((Some(stability), Some(difficulty), Some(stability_fast))) => Some(Memory {
                stability: stability as f32,
                difficulty: difficulty as f32,
                stability_fast: stability_fast as f32,
            }),
            _ => None,
        })
    }

    pub fn record_assessment(
        &self,
        session_id: Option<i64>,
        kind: AssessmentKind,
        score: f64,
        created_at: i64,
    ) -> Result<i64, StoreError> {
        self.conn.execute(
            "INSERT INTO assessments (session_id, kind, score, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![session_id, kind.as_str(), score, created_at],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Items whose concept is due, soonest first.
    pub fn due_items(&self, now: i64, limit: usize) -> Result<Vec<DueItem>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT i.id, i.concept_id, i.question, i.expected_answer, i.kind, c.due_at
             FROM items i JOIN concepts c ON c.id = i.concept_id
             WHERE c.due_at IS NOT NULL AND c.due_at <= ?1
             ORDER BY c.due_at, i.id
             LIMIT ?2",
        )?;
        let rows = stmt
            .query_map(params![now, limit as i64], |row| {
                Ok(DueItem {
                    item_id: row.get(0)?,
                    concept_id: row.get(1)?,
                    question: row.get(2)?,
                    expected_answer: row.get(3)?,
                    kind: row.get(4)?,
                    due_at: row.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// One item for each due concept, soonest first, filtered to a topic
    /// before the limit applies.
    pub fn due_concepts(
        &self,
        now: i64,
        topic_id: Option<i64>,
        limit: usize,
    ) -> Result<Vec<DueItem>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT i.id, i.concept_id, i.question, i.expected_answer, i.kind, c.due_at
             FROM concepts c
             JOIN items i ON i.id = (SELECT MIN(id) FROM items WHERE concept_id = c.id)
             WHERE c.due_at IS NOT NULL AND c.due_at <= ?1
                   AND (?2 IS NULL OR c.topic_id = ?2)
             ORDER BY c.due_at, i.id
             LIMIT ?3",
        )?;
        let rows = stmt
            .query_map(params![now, topic_id, limit as i64], |row| {
                Ok(DueItem {
                    item_id: row.get(0)?,
                    concept_id: row.get(1)?,
                    question: row.get(2)?,
                    expected_answer: row.get(3)?,
                    kind: row.get(4)?,
                    due_at: row.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Every table as one JSON document: `{ "schemaVersion": 1, "topics": [...], ... }`.
    pub fn export_json(&self) -> Result<Value, StoreError> {
        let mut doc = Map::new();
        doc.insert("schemaVersion".into(), json!(self.schema_version()?));
        for table in TABLE_NAMES {
            doc.insert((*table).into(), self.export_table(table)?);
        }
        Ok(Value::Object(doc))
    }

    fn export_table(&self, table: &str) -> Result<Value, StoreError> {
        // `table` comes only from TABLE_NAMES, never from user input.
        let mut stmt = self.conn.prepare(&format!("SELECT * FROM {table}"))?;
        let columns: Vec<String> = stmt
            .column_names()
            .map(|column| column.to_string())
            .collect();
        let mut rows = stmt.query([])?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            let mut object = Map::new();
            for (index, column) in columns.iter().enumerate() {
                object.insert(column.clone(), sql_to_json(row, index)?);
            }
            out.push(Value::Object(object));
        }
        Ok(Value::Array(out))
    }

    /// Delete every row, keeping the schema. The file stays usable.
    pub fn delete_all(&self) -> Result<(), StoreError> {
        let tx = self.conn.unchecked_transaction()?;
        for table in [
            "attempts",
            "assessments",
            "items",
            "concept_prerequisites",
            "concepts",
            "materials",
            "sessions",
            "topics",
        ] {
            tx.execute(&format!("DELETE FROM {table}"), [])?;
        }
        tx.commit()?;
        Ok(())
    }

    /// The topic with this name, created if it is new.
    pub fn ensure_topic(&self, name: &str, now: i64) -> Result<i64, StoreError> {
        self.conn.execute(
            "INSERT INTO topics (name, created_at) VALUES (?1, ?2) ON CONFLICT (name) DO NOTHING",
            params![name, now],
        )?;
        Ok(self
            .conn
            .query_row("SELECT id FROM topics WHERE name = ?1", [name], |row| {
                row.get(0)
            })?)
    }

    /// The concept with this name inside a topic, created if it is new.
    pub fn ensure_concept(&self, topic_id: i64, name: &str) -> Result<i64, StoreError> {
        self.conn.execute(
            "INSERT INTO concepts (topic_id, name) VALUES (?1, ?2)
             ON CONFLICT (topic_id, name) DO NOTHING",
            params![topic_id, name],
        )?;
        Ok(self.conn.query_row(
            "SELECT id FROM concepts WHERE topic_id = ?1 AND name = ?2",
            params![topic_id, name],
            |row| row.get(0),
        )?)
    }

    /// The topic with this name, if there is one.
    pub fn topic_id(&self, name: &str) -> Result<Option<i64>, StoreError> {
        Ok(self
            .conn
            .query_row("SELECT id FROM topics WHERE name = ?1", [name], |row| {
                row.get(0)
            })
            .optional()?)
    }

    /// Every concept of a topic, with the answer that lit it. Only a right
    /// answer with no hints, given in a lesson, counts. Reviews are rated by
    /// the learner after seeing the expected answer and are saved without a
    /// session, so they cannot light a star for the first time.
    pub fn concept_lights(&self, topic_id: i64) -> Result<Vec<ConceptLight>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT c.id, c.name, c.due_at,
                 (SELECT MIN(a.id) FROM attempts a JOIN items i ON i.id = a.item_id
                  WHERE i.concept_id = c.id AND a.correct = 1 AND a.hints_used = 0
                        AND a.session_id IS NOT NULL)
             FROM concepts c WHERE c.topic_id = ?1 ORDER BY c.id",
        )?;
        let rows = stmt
            .query_map([topic_id], |row| {
                Ok(ConceptLight {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    due_at: row.get(2)?,
                    lit_by: row.get(3)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// The id of the newest attempt, 0 before the first one.
    pub fn last_attempt_id(&self) -> Result<i64, StoreError> {
        Ok(self
            .conn
            .query_row("SELECT COALESCE(MAX(id), 0) FROM attempts", [], |row| {
                row.get(0)
            })?)
    }

    /// Start a session about one topic.
    pub fn start_topic_session(&self, topic_id: i64, now: i64) -> Result<i64, StoreError> {
        self.conn.execute(
            "INSERT INTO sessions (started_at, topic_id) VALUES (?1, ?2)",
            params![now, topic_id],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Keep the study text of a topic, replacing the one before.
    pub fn set_material(&self, topic_id: i64, text: &str) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO materials (topic_id, text) VALUES (?1, ?2)
             ON CONFLICT (topic_id) DO UPDATE SET text = excluded.text",
            params![topic_id, text],
        )?;
        Ok(())
    }

    /// The study text of the topic with this name, if it has one.
    pub fn material(&self, topic: &str) -> Result<Option<String>, StoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT m.text FROM materials m JOIN topics t ON t.id = m.topic_id
                 WHERE t.name = ?1",
                [topic],
                |row| row.get(0),
            )
            .optional()?)
    }

    /// The topics that have a study text, by name.
    pub fn topics_with_material(&self) -> Result<Vec<String>, StoreError> {
        let mut statement = self.conn.prepare(
            "SELECT t.name FROM materials m JOIN topics t ON t.id = m.topic_id ORDER BY t.name",
        )?;
        let names = statement.query_map([], |row| row.get(0))?;
        Ok(names.collect::<Result<_, _>>()?)
    }

    /// Delete the study text of a topic. What was learned stays.
    pub fn delete_material(&self, topic: &str) -> Result<(), StoreError> {
        self.conn.execute(
            "DELETE FROM materials WHERE topic_id IN (SELECT id FROM topics WHERE name = ?1)",
            [topic],
        )?;
        Ok(())
    }

    /// Keep the place in a running session, in case the window is just closed.
    pub fn note_session(&self, session_id: i64, resume_note: &str) -> Result<(), StoreError> {
        self.conn.execute(
            "UPDATE sessions SET resume_note = ?2 WHERE id = ?1",
            params![session_id, resume_note],
        )?;
        Ok(())
    }

    /// Topics as `(name, latest resume note)`, most recently studied first.
    pub fn recent_topics(&self, limit: usize) -> Result<Vec<(String, String)>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT t.name, s.resume_note
             FROM topics t JOIN sessions s ON s.id =
                 (SELECT MAX(id) FROM sessions WHERE topic_id = t.id)
             ORDER BY s.id DESC
             LIMIT ?1",
        )?;
        let rows = stmt
            .query_map([limit as i64], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// When a concept was last reviewed, in unix seconds.
    pub fn last_review_at(&self, concept_id: i64) -> Result<Option<i64>, StoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT last_review_at FROM concepts WHERE id = ?1",
                [concept_id],
                |row| row.get(0),
            )
            .optional()?
            .flatten())
    }

    /// Whether a topic exists by name.
    pub fn topic_exists(&self, name: &str) -> Result<bool, StoreError> {
        let found: Option<i64> = self
            .conn
            .query_row("SELECT id FROM topics WHERE name = ?1", [name], |row| {
                row.get(0)
            })
            .optional()?;
        Ok(found.is_some())
    }
}

fn migrate(conn: &Connection) -> Result<(), StoreError> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if !(0..=SCHEMA_VERSION).contains(&version) {
        return Err(StoreError::UnsupportedSchema {
            found: version,
            supported: SCHEMA_VERSION,
        });
    }
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(version as usize) {
        let next = index + 1;
        // BEGIN IMMEDIATE takes the write lock up front, so two processes
        // opening an old database cannot race the migration.
        let tx = rusqlite::Transaction::new_unchecked(conn, TransactionBehavior::Immediate)?;
        // The other process may have finished this step while we waited.
        let current: i64 = tx.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if current >= next as i64 {
            continue;
        }
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", next as i64)?;
        tx.commit()?;
    }
    Ok(())
}

fn sql_to_json(row: &Row<'_>, index: usize) -> rusqlite::Result<Value> {
    use rusqlite::types::Value as SqlValue;
    Ok(match row.get::<_, SqlValue>(index)? {
        SqlValue::Null => Value::Null,
        SqlValue::Integer(i) => json!(i),
        SqlValue::Real(f) => json!(f),
        SqlValue::Text(t) => Value::String(t),
        // The schema has no blobs; if one appears, export it as hex rather than lose it.
        SqlValue::Blob(bytes) => Value::String(hex(&bytes)),
    })
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(DIGITS[(byte >> 4) as usize] as char);
        out.push(DIGITS[(byte & 0x0f) as usize] as char);
    }
    out
}

/// Why a database operation failed.
#[derive(Debug, Error)]
pub enum StoreError {
    #[error("database error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error(
        "database schema version {found} is not supported (this build supports up to {supported})"
    )]
    UnsupportedSchema { found: i64, supported: i64 },
    #[error("{0} not found")]
    NotFound(&'static str),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seeded() -> (Store, i64, i64) {
        let store = Store::open_in_memory().unwrap();
        let topic = store.create_topic("Algebra", 100).unwrap();
        let concept = store.create_concept(topic, "Linear equations").unwrap();
        (store, topic, concept)
    }

    #[test]
    fn migrations_run_once() {
        let store = Store::open_in_memory().unwrap();
        assert_eq!(store.schema_version().unwrap(), SCHEMA_VERSION);
        // Re-opening the same connection path is covered by the file test.
        assert!(TABLE_NAMES.iter().all(|t| {
            store
                .conn
                .query_row(&format!("SELECT count(*) FROM {t}"), [], |r| {
                    r.get::<_, i64>(0)
                })
                .is_ok()
        }));
    }

    #[test]
    fn persists_to_a_file_and_reopens() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tutor.db");
        {
            let store = Store::open(&path).unwrap();
            store.create_topic("Biology", 1).unwrap();
        }
        let store = Store::open(&path).unwrap();
        assert!(store.topic_exists("Biology").unwrap());
        assert_eq!(store.schema_version().unwrap(), SCHEMA_VERSION);
    }

    #[test]
    fn prerequisites_round_trip_and_cascade() {
        let (store, topic, concept) = seeded();
        let base = store.create_concept(topic, "Arithmetic").unwrap();
        store.add_prerequisite(concept, base).unwrap();
        assert_eq!(store.prerequisites_of(concept).unwrap(), vec![base]);
        assert!(store.add_prerequisite(concept, concept).is_err());
        store
            .conn
            .execute("DELETE FROM concepts WHERE id = ?1", [base])
            .unwrap();
        assert!(store.prerequisites_of(concept).unwrap().is_empty());
    }

    #[test]
    fn records_the_whole_learning_history() {
        let (store, _topic, concept) = seeded();
        let item = store
            .create_item(concept, "2x = 4?", "2", "recall", 10)
            .unwrap();
        let session = store.start_session(20, "solve equations").unwrap();
        store
            .record_attempt(&NewAttempt {
                item_id: item,
                session_id: Some(session),
                answer: "1".into(),
                correct: false,
                confidence: 2,
                hints_used: 1,
                latency_ms: 9000,
                created_at: 21,
            })
            .unwrap();
        store
            .record_assessment(Some(session), AssessmentKind::Post, 0.75, 22)
            .unwrap();
        store.end_session(session, 23, "review 2x = 4").unwrap();

        let export = store.export_json().unwrap();
        assert_eq!(export["schemaVersion"], json!(1));
        assert_eq!(export["items"].as_array().unwrap().len(), 1);
        assert_eq!(export["attempts"][0]["confidence"], json!(2));
        assert_eq!(export["attempts"][0]["correct"], json!(0));
        assert_eq!(export["assessments"][0]["kind"], "post");
        assert_eq!(export["sessions"][0]["resume_note"], "review 2x = 4");
    }

    #[test]
    fn confidence_is_validated() {
        let (store, _topic, concept) = seeded();
        let item = store.create_item(concept, "q", "a", "recall", 0).unwrap();
        let bad = NewAttempt {
            item_id: item,
            session_id: None,
            answer: "x".into(),
            correct: true,
            confidence: 5,
            hints_used: 0,
            latency_ms: 1,
            created_at: 1,
        };
        assert!(matches!(
            store.record_attempt(&bad),
            Err(StoreError::Sqlite(_))
        ));
    }

    #[test]
    fn due_items_respect_time_and_limit() {
        let (store, topic, concept) = seeded();
        let other = store.create_concept(topic, "Quadratics").unwrap();
        store.create_item(concept, "q1", "a1", "recall", 0).unwrap();
        store.create_item(other, "q2", "a2", "recall", 0).unwrap();
        store
            .set_mastery(concept, 0.5, "review", Some(100), Some(50))
            .unwrap();
        store
            .set_mastery(other, 0.2, "learning", Some(300), Some(50))
            .unwrap();
        let due = store.due_items(200, 10).unwrap();
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].question, "q1");
        assert!(store.due_items(0, 10).unwrap().is_empty());
        assert_eq!(store.due_items(400, 1).unwrap().len(), 1);
    }

    #[test]
    fn delete_all_keeps_the_schema() {
        let (store, _topic, concept) = seeded();
        store.create_item(concept, "q", "a", "recall", 0).unwrap();
        store.create_topic("History", 0).unwrap();
        store.delete_all().unwrap();
        assert!(!store.topic_exists("Algebra").unwrap());
        assert!(!store.topic_exists("History").unwrap());
        let export = store.export_json().unwrap();
        for table in TABLE_NAMES {
            assert!(export[*table].as_array().unwrap().is_empty(), "{table}");
        }
        // Still usable after the wipe.
        store.create_topic("New", 0).unwrap();
        assert!(store.topic_exists("New").unwrap());
    }

    #[test]
    fn export_escapes_text_and_handles_nulls() {
        let store = Store::open_in_memory().unwrap();
        store.create_topic("Caf\u{e9} \"quoted\"\nline", 5).unwrap();
        let export = store.export_json().unwrap();
        assert_eq!(export["topics"][0]["name"], "Caf\u{e9} \"quoted\"\nline");
        assert!(export["concepts"].as_array().unwrap().is_empty());
    }

    #[test]
    fn memory_state_round_trips_after_reopening() {
        use crate::schedule::{Memory, Rating, next_review};

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tutor.db");
        let memory = Memory {
            stability: 4.5,
            difficulty: 5.25,
            stability_fast: 3.5,
        };
        {
            let store = Store::open(&path).unwrap();
            let topic = store.create_topic("Math", 1).unwrap();
            let concept = store.create_concept(topic, "Fractions").unwrap();
            let item = store
                .create_item(concept, "1/2 + 1/2?", "1", "recall", 2)
                .unwrap();
            assert_eq!(store.concept_memory(concept).unwrap(), None);
            let attempt = NewAttempt {
                item_id: item,
                session_id: None,
                answer: "1".into(),
                correct: true,
                confidence: 3,
                hints_used: 0,
                latency_ms: 1200,
                created_at: 10,
            };
            let id = store
                .record_attempt_with_memory(&attempt, &memory, "review", 500, 10)
                .unwrap();
            assert!(id > 0);
        }

        let store = Store::open(&path).unwrap();
        let concept: i64 = store
            .conn
            .query_row(
                "SELECT id FROM concepts WHERE name = 'Fractions'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let stored = store.concept_memory(concept).unwrap().unwrap();
        assert_eq!(stored, memory);
        // A later review continues from the stored state, exactly as if the
        // first review's memory had stayed in RAM.
        let continued = next_review(Some(stored), Rating::Good, 2.0, 10 + 172_800).unwrap();
        let direct = next_review(Some(memory), Rating::Good, 2.0, 10 + 172_800).unwrap();
        assert_eq!(continued, direct);
        // State columns were written as part of the same transaction.
        let state: String = store
            .conn
            .query_row(
                "SELECT state FROM concepts WHERE id = ?1",
                [concept],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(state, "review");
        let export = store.export_json().unwrap();
        assert_eq!(export["attempts"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn invalid_attempt_rolls_back_the_memory_update() {
        use crate::schedule::Memory;

        let (store, _topic, concept) = seeded();
        let item = store.create_item(concept, "q", "a", "recall", 0).unwrap();
        let bad = NewAttempt {
            item_id: item,
            session_id: None,
            answer: "x".into(),
            correct: true,
            confidence: 5, // violates CHECK (confidence BETWEEN 1 AND 4)
            hints_used: 0,
            latency_ms: 1,
            created_at: 1,
        };
        let memory = Memory {
            stability: 4.0,
            difficulty: 5.0,
            stability_fast: 3.0,
        };
        assert!(matches!(
            store.record_attempt_with_memory(&bad, &memory, "review", 100, 1),
            Err(StoreError::Sqlite(_))
        ));
        assert_eq!(store.concept_memory(concept).unwrap(), None);
        let attempts: i64 = store
            .conn
            .query_row("SELECT count(*) FROM attempts", [], |row| row.get(0))
            .unwrap();
        assert_eq!(attempts, 0);
    }

    #[test]
    fn rejects_unknown_schema_version_without_touching_the_file() {
        let dir = tempfile::tempdir().unwrap();
        for bad in [SCHEMA_VERSION + 1, -1] {
            let path = dir.path().join(format!("bad-{bad}.db"));
            {
                let conn = Connection::open(&path).unwrap();
                conn.pragma_update(None, "user_version", bad).unwrap();
            }
            let before = std::fs::read(&path).unwrap();
            let err = Store::open(&path).unwrap_err();
            assert!(
                matches!(err, StoreError::UnsupportedSchema { found, supported }
                    if found == bad && supported == SCHEMA_VERSION),
                "{err:?}"
            );
            assert_eq!(std::fs::read(&path).unwrap(), before);
            let conn = Connection::open(&path).unwrap();
            let version: i64 = conn
                .query_row("PRAGMA user_version", [], |row| row.get(0))
                .unwrap();
            assert_eq!(version, bad);
            let tables: i64 = conn
                .query_row(
                    "SELECT count(*) FROM sqlite_master WHERE type = 'table'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(tables, 0);
        }
    }

    #[test]
    fn busy_timeout_waits_for_a_short_lock() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("busy.db");
        let store = Store::open(&path).unwrap();
        store.create_topic("kept", 1).unwrap();

        let blocker = Connection::open(&path).unwrap();
        blocker.execute_batch("BEGIN IMMEDIATE;").unwrap();
        let handle = std::thread::spawn(move || store.create_topic("waited", 2));
        std::thread::sleep(Duration::from_millis(150));
        blocker.execute_batch("COMMIT;").unwrap();
        let id = handle.join().unwrap().unwrap();
        assert!(id > 0);

        let reopened = Store::open(&path).unwrap();
        assert!(reopened.topic_exists("kept").unwrap());
        assert!(reopened.topic_exists("waited").unwrap());
    }

    #[test]
    fn a_deleted_or_replaced_material_leaves_no_copy_in_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fio.db");
        let holds = |mark: &str| {
            let bytes = std::fs::read(&path).unwrap();
            bytes
                .windows(mark.len())
                .any(|part| part == mark.as_bytes())
        };
        let store = Store::open(&path).unwrap();
        let topic = store.ensure_topic("Diario", 1).unwrap();
        // Long enough to need pages of its own, as a real text does.
        store
            .set_material(topic, &"primeiro-segredo ".repeat(2000))
            .unwrap();
        store
            .set_material(topic, &"segundo-segredo ".repeat(10))
            .unwrap();
        assert!(!holds("primeiro-segredo"), "replaced text is still there");
        store.delete_material("Diario").unwrap();
        assert!(!holds("segundo-segredo"), "deleted text is still there");
    }

    #[test]
    fn a_database_from_before_materials_opens_and_gains_the_table() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("old.db");
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(MIGRATIONS[0]).unwrap();
            conn.execute_batch(
                "INSERT INTO topics (id, name, created_at) VALUES (1, 'Biologia', 1);
                 INSERT INTO sessions (started_at, topic_id, resume_note) VALUES (2, 1, 'mitose');",
            )
            .unwrap();
            conn.pragma_update(None, "user_version", 1).unwrap();
        }
        let store = Store::open(&path).unwrap();
        assert_eq!(
            store.recent_topics(3).unwrap(),
            vec![("Biologia".to_owned(), "mitose".to_owned())]
        );
        assert_eq!(store.material("Biologia").unwrap(), None);
        store.set_material(1, "antes").unwrap();
        store.set_material(1, "depois").unwrap();
        drop(store);
        let store = Store::open(&path).unwrap();
        assert_eq!(
            store.material("Biologia").unwrap().as_deref(),
            Some("depois")
        );
        // It goes with its topic.
        store
            .conn
            .execute("DELETE FROM topics WHERE id = 1", [])
            .unwrap();
        assert!(
            store.export_json().unwrap()["materials"]
                .as_array()
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn one_material_is_deleted_and_the_topic_stays() {
        let (store, topic, _concept) = seeded();
        store.set_material(topic, "texto").unwrap();
        assert_eq!(store.topics_with_material().unwrap(), ["Algebra"]);
        store.delete_material("Outro").unwrap();
        assert_eq!(store.topics_with_material().unwrap(), ["Algebra"]);
        store.delete_material("Algebra").unwrap();
        assert!(store.topics_with_material().unwrap().is_empty());
        assert_eq!(store.topic_id("Algebra").unwrap(), Some(topic));
    }

    #[test]
    fn delete_all_removes_materials() {
        let (store, topic, _concept) = seeded();
        store.set_material(topic, "texto").unwrap();
        store.delete_all().unwrap();
        assert_eq!(store.material("Algebra").unwrap(), None);
    }
}
