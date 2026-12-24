//! Pure spaced-repetition and backlog planning.
//!
//! No I/O and no clock: the caller passes `now` and `elapsed_days`. The memory
//! model is the [`fsrs`] crate (BSD-3-Clause), so the algorithm is the reference
//! implementation rather than a re-implementation.

use fsrs::{FSRS, MemoryState};
use thiserror::Error;

/// Target probability of recall used when scheduling.
pub const DEFAULT_RETENTION: f32 = 0.9;

/// Bounds accepted for persisted FSRS memory values.
const MIN_STABILITY: f32 = 0.0001;
const MAX_STABILITY: f32 = 36500.0;
const MIN_DIFFICULTY: f32 = 1.0;
const MAX_DIFFICULTY: f32 = 10.0;

/// A due item is never rescheduled sooner than this, even if FSRS says so.
pub const MIN_INTERVAL_SECS: i64 = 60;

/// A gap this long counts as an absence and triggers backlog capping.
pub const ABSENCE_AFTER_SECS: i64 = 3 * 86_400;

const SECS_PER_DAY: f64 = 86_400.0;

/// How well the learner remembered an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rating {
    Again,
    Hard,
    Good,
    Easy,
}

impl Rating {
    /// Map the 1-4 confidence recorded on an attempt to a review rating.
    pub fn from_confidence(confidence: u8) -> Option<Self> {
        match confidence {
            1 => Some(Rating::Again),
            2 => Some(Rating::Hard),
            3 => Some(Rating::Good),
            4 => Some(Rating::Easy),
            _ => None,
        }
    }

    fn fsrs_index(self) -> u32 {
        match self {
            Rating::Again => 1,
            Rating::Hard => 2,
            Rating::Good => 3,
            Rating::Easy => 4,
        }
    }
}

/// The memory strength FSRS keeps for one item.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Memory {
    pub stability: f32,
    pub difficulty: f32,
    pub stability_fast: f32,
}

impl From<MemoryState> for Memory {
    fn from(state: MemoryState) -> Self {
        Memory {
            stability: state.stability,
            difficulty: state.difficulty,
            stability_fast: state.stability_fast,
        }
    }
}

impl From<Memory> for MemoryState {
    fn from(memory: Memory) -> Self {
        MemoryState {
            stability: memory.stability,
            difficulty: memory.difficulty,
            stability_fast: memory.stability_fast,
        }
    }
}

/// What one review does to an item.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReviewOutcome {
    pub rating: Rating,
    pub memory: Memory,
    /// FSRS interval in days (fractional for short relearning steps).
    pub interval_days: f32,
    /// Unix seconds when the item should be reviewed again.
    pub due_at: i64,
}

/// Days between two unix times, for the `elapsed_days` arguments below.
/// A clock that went backwards counts as no time at all.
pub fn days_between(last_review_at: i64, now: i64) -> f32 {
    (now.saturating_sub(last_review_at).max(0) as f64 / 86_400.0) as f32
}

/// Compute the next review state. `elapsed_days` is days since the last review
/// and may be fractional, so same-day reviews use their real elapsed time.
pub fn next_review(
    previous: Option<Memory>,
    rating: Rating,
    elapsed_days: f32,
    now: i64,
) -> Result<ReviewOutcome, ScheduleError> {
    next_review_with_retention(previous, rating, elapsed_days, now, DEFAULT_RETENTION)
}

/// Like [`next_review`] with an explicit target retention.
///
/// `retention` must be finite and strictly between 0 and 1; `elapsed_days`
/// must be finite and not negative; `previous` memory values must be finite
/// and within the documented FSRS ranges.
pub fn next_review_with_retention(
    previous: Option<Memory>,
    rating: Rating,
    elapsed_days: f32,
    now: i64,
    retention: f32,
) -> Result<ReviewOutcome, ScheduleError> {
    if !retention.is_finite() || retention <= 0.0 || retention >= 1.0 {
        return Err(ScheduleError::InvalidInput(format!(
            "retention must be finite and strictly between 0 and 1, got {retention}"
        )));
    }
    if !elapsed_days.is_finite() || elapsed_days < 0.0 {
        return Err(ScheduleError::InvalidInput(format!(
            "elapsed days must be finite and not negative, got {elapsed_days}"
        )));
    }
    let previous = match previous {
        Some(memory) => {
            validate_memory(memory)?;
            Some(memory.into())
        }
        None => None,
    };
    let fsrs = FSRS::default();
    let states = fsrs
        .next_states_with_elapsed_days(previous, retention, elapsed_days)
        .map_err(|err| ScheduleError::Model(err.to_string()))?;
    let state = match rating {
        Rating::Again => states.again,
        Rating::Hard => states.hard,
        Rating::Good => states.good,
        Rating::Easy => states.easy,
    };
    let secs = (f64::from(state.interval) * SECS_PER_DAY).round() as i64;
    Ok(ReviewOutcome {
        rating,
        memory: state.memory.into(),
        interval_days: state.interval,
        due_at: now.saturating_add(secs.max(MIN_INTERVAL_SECS)),
    })
}

/// The rating whose interval is the FSRS index, exposed for UI ordering.
impl Rating {
    pub fn index(self) -> u32 {
        self.fsrs_index()
    }
}

/// True when `last_active` is far enough back to count as an absence.
pub fn is_absence(last_active: i64, now: i64) -> bool {
    now.saturating_sub(last_active) >= ABSENCE_AFTER_SECS
}

/// A capped view of the due queue that keeps everything it did not offer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueWindow<T> {
    /// Items to show now, in the original order.
    pub offered: Vec<T>,
    /// Items kept for later: never deleted, just not shown yet.
    pub deferred: Vec<T>,
}

impl<T> DueWindow<T> {
    /// Every item, offered first then deferred.
    pub fn into_all(self) -> Vec<T> {
        let mut all = self.offered;
        all.extend(self.deferred);
        all
    }

    /// Number of items represented (offered + deferred).
    pub fn total(&self) -> usize {
        self.offered.len() + self.deferred.len()
    }
}

/// Split `due` into at most `cap` offered items and the rest deferred.
pub fn cap_due<T>(due: Vec<T>, cap: usize) -> DueWindow<T> {
    let mut iter = due.into_iter();
    let offered: Vec<T> = iter.by_ref().take(cap).collect();
    DueWindow {
        offered,
        deferred: iter.collect(),
    }
}

/// Plan a review session: the cap always applies, so at most `cap` items are
/// offered. A long absence may only lower the effective cap, never raise it.
/// Nothing is ever dropped: everything above the cap is deferred.
pub fn plan_review<T>(due: Vec<T>, cap: usize, _last_active: i64, _now: i64) -> DueWindow<T> {
    cap_due(due, cap)
}

fn validate_memory(memory: Memory) -> Result<(), ScheduleError> {
    let stability_ok =
        memory.stability.is_finite() && (MIN_STABILITY..=MAX_STABILITY).contains(&memory.stability);
    let difficulty_ok = memory.difficulty.is_finite()
        && (MIN_DIFFICULTY..=MAX_DIFFICULTY).contains(&memory.difficulty);
    let stability_fast_ok = memory.stability_fast.is_finite()
        && (MIN_STABILITY..=MAX_STABILITY).contains(&memory.stability_fast);
    if !stability_ok || !difficulty_ok || !stability_fast_ok {
        return Err(ScheduleError::InvalidInput(format!(
            "memory values are out of range: stability={}, difficulty={}, stability_fast={}",
            memory.stability, memory.difficulty, memory.stability_fast
        )));
    }
    Ok(())
}

/// Why a review could not be scheduled.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ScheduleError {
    #[error("the FSRS model rejected the input: {0}")]
    Model(String),
    #[error("invalid schedule input: {0}")]
    InvalidInput(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_review_orders_ratings() {
        let now = 1_000_000;
        let again = next_review(None, Rating::Again, 0.0, now).unwrap();
        let hard = next_review(None, Rating::Hard, 0.0, now).unwrap();
        let good = next_review(None, Rating::Good, 0.0, now).unwrap();
        let easy = next_review(None, Rating::Easy, 0.0, now).unwrap();
        assert!(again.due_at < hard.due_at);
        assert!(hard.due_at < good.due_at);
        assert!(good.due_at < easy.due_at);
        assert!(again.due_at >= now + MIN_INTERVAL_SECS);
    }

    #[test]
    fn review_is_deterministic_and_uses_injected_time() {
        let memory = Some(Memory {
            stability: 4.0,
            difficulty: 5.0,
            stability_fast: 3.2,
        });
        let a = next_review(memory, Rating::Good, 3.0, 100_000).unwrap();
        let b = next_review(memory, Rating::Good, 3.0, 100_000).unwrap();
        let c = next_review(memory, Rating::Good, 3.0, 200_000).unwrap();
        assert_eq!(a, b);
        assert_eq!(c.due_at - a.due_at, 100_000);
        assert_eq!(a.interval_days, c.interval_days);
    }

    #[test]
    fn good_review_strengthens_memory() {
        let now = 0;
        let first = next_review(None, Rating::Good, 0.0, now).unwrap();
        let second = next_review(Some(first.memory), Rating::Good, 5.0, now).unwrap();
        assert!(second.memory.stability > first.memory.stability);
    }

    #[test]
    fn confidence_maps_to_rating() {
        assert_eq!(Rating::from_confidence(1), Some(Rating::Again));
        assert_eq!(Rating::from_confidence(4), Some(Rating::Easy));
        assert_eq!(Rating::from_confidence(0), None);
        assert_eq!(Rating::from_confidence(5), None);
    }

    #[test]
    fn absence_threshold() {
        assert!(!is_absence(0, ABSENCE_AFTER_SECS - 1));
        assert!(is_absence(0, ABSENCE_AFTER_SECS));
    }

    #[test]
    fn capping_never_loses_items() {
        let due: Vec<u32> = (0..10).collect();
        let window = cap_due(due.clone(), 3);
        assert_eq!(window.offered, vec![0, 1, 2]);
        assert_eq!(window.deferred, vec![3, 4, 5, 6, 7, 8, 9]);
        assert_eq!(window.total(), 10);
        assert_eq!(window.into_all(), due);
    }

    #[test]
    fn zero_cap_defers_everything() {
        let window = cap_due(vec!["a", "b"], 0);
        assert!(window.offered.is_empty());
        assert_eq!(window.deferred, vec!["a", "b"]);
    }

    #[test]
    fn review_cap_applies_with_or_without_absence() {
        let due: Vec<u32> = (0..50).collect();
        let absent = plan_review(due.clone(), 8, 0, 30 * 86_400);
        assert_eq!(absent.offered.len(), 8);
        assert_eq!(absent.deferred.len(), 42);
        assert_eq!(absent.total(), 50);
        let present = plan_review(due, 8, 30 * 86_400 - 10, 30 * 86_400);
        assert_eq!(present.offered.len(), 8);
        assert_eq!(present.deferred.len(), 42);
        assert_eq!(present.total(), 50);
    }

    #[test]
    fn same_day_review_uses_fractional_elapsed_days() {
        let memory = Some(Memory {
            stability: 4.0,
            difficulty: 5.0,
            stability_fast: 3.2,
        });
        let now = 100_000;
        let immediate = next_review(memory, Rating::Good, 0.0, now).unwrap();
        let quarter_day = next_review(memory, Rating::Good, 0.25, now).unwrap();
        let whole_day = next_review(memory, Rating::Good, 1.0, now).unwrap();
        assert_ne!(immediate.memory, quarter_day.memory);
        assert_ne!(quarter_day.interval_days, whole_day.interval_days);
        assert!(quarter_day.interval_days > 0.0);
    }

    #[test]
    fn rejects_invalid_retention_and_memory_values() {
        let now = 1_000;
        for retention in [f32::NAN, f32::INFINITY, 0.0, -0.5, 1.0, 1.5] {
            let err =
                next_review_with_retention(None, Rating::Good, 1.0, now, retention).unwrap_err();
            assert!(
                matches!(err, ScheduleError::InvalidInput(_)),
                "retention {retention}: {err:?}"
            );
        }
        for elapsed in [f32::NAN, f32::INFINITY, -1.0] {
            let err = next_review(None, Rating::Good, elapsed, now).unwrap_err();
            assert!(
                matches!(err, ScheduleError::InvalidInput(_)),
                "elapsed {elapsed}: {err:?}"
            );
        }
        let base = Memory {
            stability: 4.0,
            difficulty: 5.0,
            stability_fast: 3.2,
        };
        let bad_memories = [
            Memory {
                stability: f32::NAN,
                ..base
            },
            Memory {
                stability: -1.0,
                ..base
            },
            Memory {
                stability: 100_000.0,
                ..base
            },
            Memory {
                difficulty: 0.5,
                ..base
            },
            Memory {
                difficulty: 11.0,
                ..base
            },
            Memory {
                stability_fast: f32::INFINITY,
                ..base
            },
        ];
        for memory in bad_memories {
            let err = next_review(Some(memory), Rating::Good, 1.0, now).unwrap_err();
            assert!(
                matches!(err, ScheduleError::InvalidInput(_)),
                "{memory:?}: {err:?}"
            );
        }
    }
}
