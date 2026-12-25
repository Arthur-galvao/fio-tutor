//! Local learning engine for the tutor.
//!
//! No UI. [`tutor`] runs a lesson on top of the independent modules:
//!
//! - [`tutor`]: turns what the learner asks for into the next step of a lesson.
//! - [`lesson`]: the requests and steps shared with the screens.
//! - [`material`]: the learner's own study text, cleaned, bounded and framed as data.
//! - [`acp`]: client for the Agent Client Protocol (v1) speaking to `agy acp`.
//! - [`agy`]: locating the Antigravity CLI and its install commands.
//! - [`store`]: local SQLite memory (topics, concepts, items, attempts, sessions, assessments).
//! - [`sky`]: the constellation of one topic, from what the store holds.
//! - [`schedule`]: pure spaced-repetition and backlog planning with injected time.
//! - [`protocol`]: extracting one JSON object from a model reply.

pub mod acp;
pub mod agy;
pub mod lesson;
pub mod material;
pub mod protocol;
pub mod schedule;
pub mod sky;
pub mod store;
pub mod tutor;
pub mod visual;

mod process;
