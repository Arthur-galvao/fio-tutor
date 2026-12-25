//! What lights a star, and what each mission asks of the tutor.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;

use tutor_core::acp::AcpConfig;
use tutor_core::agy::AgyError;
use tutor_core::lesson::{Ask, Kind, Reply, Step, Trouble};
use tutor_core::schedule::{Rating, next_review};
use tutor_core::sky::{Mission, Sky};
use tutor_core::store::{NewAttempt, Store};
use tutor_core::tutor::{Agent, Tutor};

struct Mock(PathBuf);

impl Agent for Mock {
    fn find(&self) -> Option<AcpConfig> {
        let program = env!("CARGO_BIN_EXE_mock-acp-agent");
        let mut config = AcpConfig::new(program, self.0.join("agent"))
            .with_timeouts(Duration::from_secs(10), Duration::from_secs(10))
            .with_shutdown_grace(Duration::from_millis(300));
        config
            .env
            .push(("MOCK_ACP_SCENARIO".into(), "lesson".into()));
        Some(config)
    }

    fn install(&self) -> Result<(), AgyError> {
        Ok(())
    }
}

struct Bench {
    tutor: Tutor<Mock>,
    clock: Arc<AtomicI64>,
    dir: tempfile::TempDir,
}

impl Bench {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let clock = Arc::new(AtomicI64::new(1_800_000_000));
        let store = Store::open(dir.path().join("fio.db")).unwrap();
        let time = clock.clone();
        let tutor = Tutor::new(Mock(dir.path().to_path_buf()), store, move || {
            time.load(Ordering::SeqCst)
        });
        Bench { tutor, clock, dir }
    }

    fn step(&mut self, ask: Ask) -> Step {
        match self.tutor.handle(ask) {
            Reply::Step(step) => step,
            other => panic!("expected a step, got {other:?}"),
        }
    }

    fn open(&mut self) -> Sky {
        match self.tutor.handle(Ask::Open {
            topic: "Juros".into(),
            minutes: 5,
        }) {
            Reply::Sky(sky) => sky,
            other => panic!("expected the sky, got {other:?}"),
        }
    }

    fn mission(&mut self, mission: Mission) -> Step {
        self.step(Ask::Mission {
            topic: "Juros".into(),
            minutes: 10,
            mission,
        })
    }

    /// Start a lesson and get to its question with two choices.
    fn reach_question(&mut self) {
        let start = Ask::Open {
            topic: "Juros".into(),
            minutes: 5,
        };
        assert_eq!(self.step(start).kind, Kind::Explain);
        assert_eq!(self.step(Ask::Continue).kind, Kind::Question);
    }

    fn pass_a_month(&self) {
        self.clock.fetch_add(30 * 86_400, Ordering::SeqCst);
    }

    /// Ideas already answered right without help.
    fn seed(&self, names: &[&str]) {
        let store = Store::open(self.dir.path().join("fio.db")).unwrap();
        let now = self.clock.load(Ordering::SeqCst);
        let topic = store.ensure_topic("Juros", now).unwrap();
        let session = store.start_topic_session(topic, now).unwrap();
        for name in names {
            let concept = store.ensure_concept(topic, name).unwrap();
            let item = store
                .create_item(concept, name, "resposta", "recall", now)
                .unwrap();
            store
                .record_attempt(&NewAttempt {
                    item_id: item,
                    session_id: Some(session),
                    answer: "resposta".into(),
                    correct: true,
                    confidence: 3,
                    hints_used: 0,
                    latency_ms: 1,
                    created_at: now,
                })
                .unwrap();
        }
    }

    fn prompts(&self) -> String {
        std::fs::read_to_string(self.dir.path().join("agent/prompts.log")).unwrap()
    }
}

fn names(sky: &Sky) -> Vec<&str> {
    sky.stars.iter().map(|star| star.name.as_str()).collect()
}

#[test]
fn an_answer_without_help_lights_a_star_that_stays_lit() {
    let mut bench = Bench::new();
    bench.reach_question();
    bench.step(Ask::Answer("R$ 121".into()));
    let end = bench.step(Ask::Stop).sky.unwrap();
    assert_eq!(names(&end), ["juro sobre juro"]);
    assert!(end.stars[0].fresh && end.practiced);

    let later = bench.open();
    assert!(!later.stars[0].fresh && !later.stars[0].due);

    bench.pass_a_month();
    let due = bench.open();
    assert!(due.stars[0].due);
    assert_eq!(due.missions(), [Mission::NewIdea, Mission::Review]);

    // Forgetting it in a review changes nothing about the star.
    assert!(bench.mission(Mission::Review).review);
    bench.step(Ask::Answer("não sei".into()));
    let done = bench.step(Ask::Answer("Não lembrei".into()));
    assert_eq!(done.kind, Kind::End);
    assert_eq!(names(&done.sky.unwrap()), ["juro sobre juro"]);
}

#[test]
fn help_mistakes_and_half_memories_light_nothing() {
    let mut bench = Bench::new();
    bench.reach_question();
    bench.step(Ask::Stuck);
    bench.step(Ask::Answer("11".into()));
    let end = bench.step(Ask::Stop).sky.unwrap();
    assert!(end.stars.is_empty() && end.practiced);
    assert_eq!(end.next.as_deref(), Some("juro sobre juro"));

    bench.pass_a_month();
    assert!(bench.mission(Mission::Review).review);
    bench.step(Ask::Answer("acho que sim".into()));
    let done = bench.step(Ask::Answer("Mais ou menos".into()));
    assert!(done.sky.unwrap().stars.is_empty());
}

#[test]
fn retrying_after_the_answer_was_shown_lights_nothing() {
    let mut bench = Bench::new();
    bench.reach_question();
    bench.step(Ask::Answer("R$ 120".into()));
    assert_eq!(bench.step(Ask::Continue).kind, Kind::Question);
    bench.step(Ask::Answer("R$ 121".into()));
    let end = bench.step(Ask::Stop).sky.unwrap();
    assert!(end.stars.is_empty() && end.practiced);

    // A later lesson asks without having just shown the answer.
    assert_eq!(bench.mission(Mission::NewIdea).kind, Kind::Explain);
    assert_eq!(bench.step(Ask::Continue).kind, Kind::Question);
    bench.step(Ask::Answer("R$ 121".into()));
    let end = bench.step(Ask::Stop).sky.unwrap();
    assert_eq!(names(&end), ["juro sobre juro"]);
}

#[test]
fn a_self_rated_review_cannot_light_a_star() {
    let mut bench = Bench::new();
    bench.reach_question();
    bench.step(Ask::Answer("R$ 120".into()));
    bench.step(Ask::Stop);

    bench.pass_a_month();
    assert!(bench.mission(Mission::Review).review);
    bench.step(Ask::Answer("um palpite errado".into()));
    let done = bench.step(Ask::Answer("Lembrei".into()));
    assert!(done.sky.unwrap().stars.is_empty());
    assert!(bench.open().stars.is_empty());
}

#[test]
fn a_topic_review_is_not_crowded_out_by_other_topics() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path().join("fio.db")).unwrap();
    let memory = next_review(None, Rating::Good, 0.0, 1).unwrap().memory;
    // The other topics are overdue for longer than the first one.
    let [juros, _, _] = [("Juros", 30), ("Violão", 10), ("Cozinha", 20)].map(|(name, due_at)| {
        let topic = store.ensure_topic(name, 1).unwrap();
        for n in 0..8 {
            let concept = store.ensure_concept(topic, &format!("ideia {n}")).unwrap();
            for question in ["primeira", "segunda"] {
                let item = store
                    .create_item(concept, question, "resposta", "recall", 1)
                    .unwrap();
                let attempt = NewAttempt {
                    item_id: item,
                    session_id: None,
                    answer: "resposta".into(),
                    correct: true,
                    confidence: 3,
                    hints_used: 0,
                    latency_ms: 1,
                    created_at: 1,
                };
                store
                    .record_attempt_with_memory(&attempt, &memory, "review", due_at, 1)
                    .unwrap();
            }
        }
        topic
    });

    let due = store.due_concepts(100, Some(juros), 5).unwrap();
    assert_eq!(due.len(), 5);
    assert!(
        due.iter()
            .all(|item| item.due_at == 30 && item.question == "primeira")
    );
    let mut concepts: Vec<i64> = due.iter().map(|item| item.concept_id).collect();
    concepts.dedup();
    assert_eq!(concepts.len(), 5);
    // Without a topic, the longest overdue come first.
    let all = store.due_concepts(100, None, 5).unwrap();
    assert!(all.iter().all(|item| item.due_at == 10));
}

#[test]
fn a_challenge_gives_no_help_and_names_what_it_combines() {
    let mut bench = Bench::new();
    bench.seed(&["taxa", "tempo"]);
    assert_eq!(
        bench.open().missions(),
        [Mission::NewIdea, Mission::Challenge]
    );
    // The mock first tries to explain; the app asks for a question instead.
    let step = bench.mission(Mission::Challenge);
    assert_eq!(step.kind, Kind::Question);
    assert!(step.challenge && step.choices.is_empty() && step.visual.is_none());
    assert!(matches!(
        bench.tutor.handle(Ask::Stuck),
        Reply::Trouble(Trouble { .. })
    ));
    let prompts = bench.prompts();
    assert!(prompts.contains(r#""mission":"challenge""#));
    assert!(prompts.contains(r#""concepts":["taxa","tempo"]"#));
    assert!(prompts.contains(r#""minutes":10"#));
}

#[test]
fn a_new_idea_tells_the_tutor_what_is_already_lit() {
    let mut bench = Bench::new();
    bench.seed(&["taxa"]);
    assert_eq!(bench.mission(Mission::NewIdea).kind, Kind::Explain);
    let prompts = bench.prompts();
    assert!(prompts.contains(r#""mission":"new_idea""#));
    assert!(prompts.contains(r#""already_lit":["taxa"]"#));
}
