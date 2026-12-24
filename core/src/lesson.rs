//! What a screen can ask for, and what it gets back.

use crate::visual::Visual;

/// Whether the tutor can reach the learner's own Antigravity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Engine {
    Checking,
    Missing,
    SignedOut,
    Ready,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Explain,
    Question,
    Feedback,
    End,
}

/// One screen of a lesson.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub kind: Kind,
    pub title: String,
    pub body: Vec<String>,
    pub visual: Option<Visual>,
    /// Empty means a free answer.
    pub choices: Vec<String>,
    pub path: Vec<String>,
    pub at: usize,
    /// A review runs without the AI, so the lesson cannot be bent.
    pub review: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Topic {
    pub name: String,
    pub resume: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    /// What to show on the first screen.
    Home,
    Install,
    SignIn,
    Start {
        topic: String,
        minutes: u8,
    },
    /// Index into [`Home::topics`].
    Resume(usize),
    Review,
    Continue,
    Answer(String),
    Stuck,
    Known,
    Deeper,
    Stop,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Home {
    pub engine: Engine,
    pub topics: Vec<Topic>,
    pub reviews: usize,
}

/// Something went wrong; the same request can be tried again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trouble {
    pub title: String,
    pub body: String,
}

// One reply exists at a time, so its size does not matter.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, PartialEq)]
pub enum Reply {
    Home(Home),
    Step(Step),
    Trouble(Trouble),
}
