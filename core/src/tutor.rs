//! Runs one lesson at a time: asks the agent for the next step, checks what
//! came back, and keeps the learner's place and reviews on this computer.
//!
//! Teaching rules and their sources are in `docs/ENSINO.md`. Those that can be
//! enforced here are enforced, not only requested in the prompt.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Deserialize;
use serde_json::{Value, json};

use crate::acp::{AcpClient, AcpConfig, AcpError, Interrupt, PromptEvent, StopReason};
use crate::agy;
use crate::lesson::{Ask, Engine, Home, Kind, Reply, Step, Topic, Trouble};
use crate::material::Material;
use crate::protocol::extract_json;
use crate::schedule::{Rating, days_between, next_review};
use crate::sky::{Mission, Sky};
use crate::store::{DueItem, NewAttempt, Store, StoreError};
use crate::visual::{self, Visual};

/// The most questions one review offers, however many are waiting.
pub const REVIEW_CAP: usize = 5;
const RECENT_TOPICS: usize = 3;
const SIGN_IN_WAIT: Duration = Duration::from_secs(5 * 60);
const REQUEST_WAIT: Duration = Duration::from_secs(45);
const PROMPT_WAIT: Duration = Duration::from_secs(120);
const REPLY_LIMIT: usize = 256 * 1024;

const RULES: &str = include_str!("tutor_rules.md");
const RECALL: [&str; 3] = ["Lembrei", "Mais ou menos", "Não lembrei"];

/// Where the agent comes from. Tests put a scripted one here.
pub trait Agent: Send {
    /// How to start it, or `None` if it is not installed.
    fn find(&self) -> Option<AcpConfig>;
    fn install(&self) -> Result<(), agy::AgyError>;
}

/// The learner's own Antigravity CLI, unmodified.
pub struct Antigravity {
    /// An empty folder, so that the agent has no files of the user around it.
    pub cwd: PathBuf,
}

impl Agent for Antigravity {
    fn find(&self) -> Option<AcpConfig> {
        agy::find_agy().ok().map(|program| {
            AcpConfig::new(program, &self.cwd).with_timeouts(REQUEST_WAIT, PROMPT_WAIT)
        })
    }

    fn install(&self) -> Result<(), agy::AgyError> {
        agy::install()
    }
}

/// Unix seconds from the system clock.
pub fn system_clock() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs() as i64)
}

/// The step format the agent has to follow.
#[derive(Clone, Debug, Deserialize)]
struct Turn {
    kind: String,
    title: String,
    #[serde(default)]
    body: Vec<String>,
    #[serde(default)]
    choices: Vec<String>,
    path: Vec<String>,
    at: usize,
    #[serde(default)]
    correct: Option<bool>,
    #[serde(default)]
    check: Option<Check>,
    #[serde(default)]
    next: String,
    #[serde(default)]
    visual: Option<Value>,
    /// `visual` once it passed the checks.
    #[serde(skip)]
    drawn: Option<Visual>,
}

/// What a question tests, in a form that still makes sense days later.
#[derive(Clone, Debug, Deserialize)]
struct Check {
    concept: String,
    question: String,
    answer: String,
    #[serde(default)]
    right_choice: Option<String>,
}

struct Pending {
    check: Check,
    hints: u32,
    claimed_known: bool,
    asked: Instant,
    /// The answer is on disk; only the agent's feedback is still missing.
    saved: bool,
}

/// How a lesson was asked for.
enum Plan {
    Open,
    NewIdea {
        concept: Option<String>,
        lit: Vec<String>,
    },
    Challenge(Vec<String>),
}

struct Lesson {
    /// Free questions only, and no help.
    challenge: bool,
    /// The newest attempt before this session.
    since: i64,
    /// An answer was recorded in this session.
    practiced: bool,
    topic: String,
    topic_id: i64,
    session_id: i64,
    step: Step,
    next: String,
    pending: Option<Pending>,
    /// Help asked for since the last answer.
    hints: u32,
    claimed_known: bool,
    /// The learner answered at least once without help.
    checked: bool,
    /// Questions answered wrong, whose answer the feedback then showed.
    revealed: Vec<Revealed>,
}

/// Asking one of these again is not an unaided question.
struct Revealed {
    concept: String,
    question: String,
    answer: String,
}

impl Revealed {
    fn of(check: &Check) -> Revealed {
        let plain = |text: &str| {
            text.chars()
                .filter(|c| c.is_alphanumeric())
                .flat_map(char::to_lowercase)
                .collect()
        };
        Revealed {
            concept: plain(&check.concept),
            question: plain(&check.question),
            answer: plain(&check.answer),
        }
    }

    /// The same idea, asked in the same words or with the same answer.
    fn gives_away(&self, check: &Check) -> bool {
        let other = Revealed::of(check);
        self.concept == other.concept
            && (self.question == other.question || self.answer == other.answer)
    }
}

struct Review {
    /// Set when the review was started from a topic's sky.
    topic: Option<(i64, String)>,
    since: i64,
    queue: Vec<DueItem>,
    at: usize,
    /// What the learner wrote, once the expected answer is on screen.
    written: Option<String>,
    asked: Instant,
}

struct Link {
    client: AcpClient,
    session_id: String,
    /// The agent has not been told the rules and the place yet.
    fresh: bool,
    /// What was wrong with the last visual. It goes along with the next event,
    /// so a mistake in a drawing never costs a round trip.
    visual_problem: Option<String>,
}

/// Why no step came back.
#[derive(Debug)]
enum Fail {
    Acp(AcpError),
    Store(StoreError),
    /// Two replies in a row did not follow the format.
    Muddled,
    /// The agent stopped before finishing.
    CutShort,
    /// The request does not fit what is on screen.
    OutOfPlace,
}

impl From<AcpError> for Fail {
    fn from(err: AcpError) -> Self {
        Fail::Acp(err)
    }
}

impl From<StoreError> for Fail {
    fn from(err: StoreError) -> Self {
        Fail::Store(err)
    }
}

/// Lets the window end a request that is still waiting for the agent. Once
/// pulled, every request fails at once until the brake is released.
#[derive(Clone, Default)]
pub struct Brake(Arc<Mutex<BrakeState>>);

#[derive(Default)]
struct BrakeState {
    pulled: bool,
    /// The app is closing: never released again.
    shut: bool,
    live: Option<Interrupt>,
}

impl Brake {
    pub fn pull(&self) {
        let mut state = self.lock();
        state.pulled = true;
        if let Some(live) = state.live.take() {
            live.fire();
        }
    }

    pub fn shut(&self) {
        self.lock().shut = true;
        self.pull();
    }

    pub fn release(&self) {
        let mut state = self.lock();
        state.pulled = state.shut;
    }

    /// The app is closing: nothing may be started any more.
    pub fn is_shut(&self) -> bool {
        self.lock().shut
    }

    /// Puts a new client under the brake.
    fn hold(&self, client: &AcpClient) {
        let mut state = self.lock();
        if state.pulled {
            client.interrupt().fire();
        } else {
            state.live = Some(client.interrupt());
        }
    }

    fn lock(&self) -> MutexGuard<'_, BrakeState> {
        self.0.lock().unwrap_or_else(|err| err.into_inner())
    }
}

pub struct Tutor<A> {
    agent: A,
    store: Store,
    clock: Box<dyn Fn() -> i64 + Send>,
    engine: Engine,
    topics: Vec<Topic>,
    link: Option<Link>,
    lesson: Option<Lesson>,
    review: Option<Review>,
    /// The study text of the lesson being run, told to each new conversation.
    material: Option<Material>,
    brake: Brake,
}

impl<A: Agent> Tutor<A> {
    pub fn new(agent: A, store: Store, clock: impl Fn() -> i64 + Send + 'static) -> Self {
        Self {
            agent,
            store,
            clock: Box::new(clock),
            engine: Engine::Checking,
            topics: Vec::new(),
            link: None,
            lesson: None,
            review: None,
            material: None,
            brake: Brake::default(),
        }
    }

    pub fn with_brake(mut self, brake: Brake) -> Self {
        self.brake = brake;
        self
    }

    /// Serve one request. Blocks, so it belongs on its own thread.
    pub fn handle(&mut self, ask: Ask) -> Reply {
        match self.serve(ask) {
            Ok(reply) => reply,
            Err(fail) => self.explain(fail),
        }
    }

    fn serve(&mut self, ask: Ask) -> Result<Reply, Fail> {
        match ask {
            Ask::Home => {
                self.lesson = None;
                self.review = None;
                self.home()
            }
            Ask::Install => {
                if self.agent.find().is_none() && self.agent.install().is_err() {
                    return Ok(trouble(
                        "O Antigravity não foi instalado",
                        "Confira a sua internet e tente de novo.",
                    ));
                }
                self.engine = Engine::Checking;
                self.home()
            }
            Ask::SignIn => self.sign_in(),
            Ask::Start { topic, minutes } => self.start(topic, minutes),
            Ask::StartWith {
                topic,
                minutes,
                material,
            } => {
                let known = self.note_of(&topic)?;
                self.begin(topic, minutes, known, Plan::Open, Some(material))
            }
            Ask::Open { topic, minutes } => match self.sky(&topic, None, false)? {
                Some(sky) => {
                    self.lesson = None;
                    self.review = None;
                    Ok(Reply::Sky(sky))
                }
                None => self.start(topic, minutes),
            },
            Ask::Mission {
                topic,
                minutes,
                mission,
            } => self.mission(topic, minutes, mission),
            Ask::ForgetMaterial(topic) => {
                self.store.delete_material(&topic)?;
                self.material = None;
                self.home()
            }
            Ask::Resume(index) => {
                let topic = self.topics.get(index).cloned().ok_or(Fail::OutOfPlace)?;
                self.begin(topic.name, 15, Some(topic.resume), Plan::Open, None)
            }
            Ask::Review => self.start_review(None),
            Ask::Stop => self.stop(),
            ask if self.review.is_some() => self.review_step(ask),
            ask => self.lesson_step(ask),
        }
    }

    // ---- first screen ----

    fn home(&mut self) -> Result<Reply, Fail> {
        self.topics = self
            .store
            .recent_topics(RECENT_TOPICS)?
            .into_iter()
            .map(|(name, resume)| Topic { name, resume })
            .collect();
        if self.engine != Engine::Ready {
            self.engine = if self.agent.find().is_none() {
                Engine::Missing
            } else if !self.topics.is_empty() {
                // Signed in before. If that ended, the first request says so.
                Engine::Ready
            } else if self.engine == Engine::SignedOut {
                // Already known, and asking again could keep the learner waiting.
                Engine::SignedOut
            } else {
                match self.connect() {
                    Ok(()) => Engine::Ready,
                    Err(AcpError::AuthRequired) => Engine::SignedOut,
                    Err(err) => return Err(err.into()),
                }
            };
        }
        let reviews = self.due(None)?.len();
        Ok(Reply::Home(Home {
            engine: self.engine,
            topics: self.topics.clone(),
            materials: self.store.topics_with_material()?,
            reviews,
        }))
    }

    fn sign_in(&mut self) -> Result<Reply, Fail> {
        self.link = None;
        let config = self.agent.find().ok_or(AcpError::NotInstalled)?;
        let mut client = AcpClient::launch(config.for_sign_in(SIGN_IN_WAIT))?;
        self.brake.hold(&client);
        client.initialize()?;
        client.authenticate("oauth-personal")?;
        client.shutdown()?;
        self.engine = Engine::Checking;
        self.connect()?;
        self.engine = Engine::Ready;
        self.home()
    }

    // ---- talking to the agent ----

    fn connect(&mut self) -> Result<(), AcpError> {
        // A pulled brake leaves a connection that no longer works.
        if self.link.is_some() && self.brake.lock().live.is_some() {
            return Ok(());
        }
        let config = self.agent.find().ok_or(AcpError::NotInstalled)?;
        let cwd = absolute(&config.cwd)?;
        let client = AcpClient::launch(config)?;
        self.brake.hold(&client);
        client.initialize()?;
        let session_id = client.new_session(&cwd)?.session_id;
        self.link = Some(Link {
            client,
            session_id,
            fresh: true,
            visual_problem: None,
        });
        Ok(())
    }

    fn say(&mut self, text: &str) -> Result<String, Fail> {
        let result = self.say_once(text);
        // After anything but a plain answer the connection is in an unknown
        // state. The next request opens a new one and retells the place.
        if result.is_err() {
            self.link = None;
        }
        result
    }

    fn say_once(&mut self, text: &str) -> Result<String, Fail> {
        let link = self.link.as_ref().ok_or(Fail::OutOfPlace)?;
        let mut stream = link.client.prompt(&link.session_id, text)?;
        let mut reply = String::new();
        while let Some(event) = stream.next_event()? {
            match event {
                PromptEvent::Text(piece) => {
                    if reply.len() + piece.len() > REPLY_LIMIT {
                        return Err(Fail::Muddled);
                    }
                    reply.push_str(&piece);
                }
                PromptEvent::Done(outcome) => {
                    return if outcome.stop_reason == StopReason::EndTurn {
                        Ok(reply)
                    } else {
                        Err(Fail::CutShort)
                    };
                }
                _ => {}
            }
        }
        Err(Fail::CutShort)
    }

    /// Send one event and get a step that passed every check, asking for a
    /// correction once.
    fn turn(
        &mut self,
        event: &Value,
        accept: impl Fn(&Turn) -> Result<(), String>,
    ) -> Result<Turn, Fail> {
        self.connect()?;
        let mut event = event.clone();
        if let Some(link) = &mut self.link
            && let Some(problem) = link.visual_problem.take()
        {
            event["visual_not_shown"] = json!(problem);
        }
        let mut text = event.to_string();
        if let Some(link) = &mut self.link
            && std::mem::take(&mut link.fresh)
        {
            let place = self.lesson.as_ref().map(|lesson| {
                json!({
                    "event": "context",
                    "topic": lesson.topic,
                    "last_title": lesson.step.title,
                    "last_body": lesson.step.body,
                    "path": lesson.step.path,
                    "at": lesson.step.at,
                    "open_question": lesson.pending.as_ref().map(|p| &p.check.question),
                    "mission": lesson.challenge.then_some("challenge"),
                })
                .to_string()
            });
            let material = self.material.as_ref().map(Material::prompt);
            text = [Some(RULES.to_owned()), material, place, Some(text)]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join("\n\n");
        }
        for _ in 0..2 {
            let reply = self.say(&text)?;
            let problem = match extract_json::<Turn>(&reply) {
                Ok(mut turn) => match well_formed(&turn).and_then(|()| accept(&turn)) {
                    Ok(()) => {
                        match turn.visual.take().map(|raw| visual::parse(&raw)) {
                            Some(Ok(visual)) => turn.drawn = Some(visual),
                            Some(Err(problem)) => {
                                if let Some(link) = &mut self.link {
                                    link.visual_problem = Some(problem);
                                }
                            }
                            None => {}
                        }
                        return Ok(turn);
                    }
                    Err(problem) => problem,
                },
                Err(err) => err.repair_hint().to_owned(),
            };
            text = json!({"event": "fix_your_last_reply", "problem": problem}).to_string();
        }
        self.link = None;
        Err(Fail::Muddled)
    }

    // ---- lesson ----

    /// Where the learner stopped in this topic, if they were ever in it.
    fn note_of(&self, topic: &str) -> Result<Option<String>, Fail> {
        Ok(self
            .store
            .recent_topics(usize::MAX >> 1)?
            .into_iter()
            .find(|(name, _)| name == topic)
            .map(|(_, note)| note))
    }

    fn start(&mut self, topic: String, minutes: u8) -> Result<Reply, Fail> {
        let known = self.note_of(&topic)?;
        self.begin(topic, minutes, known, Plan::Open, None)
    }

    /// The sky of a topic that has at least one idea.
    fn sky(&self, topic: &str, since: Option<i64>, practiced: bool) -> Result<Option<Sky>, Fail> {
        let Some(id) = self.store.topic_id(topic)? else {
            return Ok(None);
        };
        let concepts = self.store.concept_lights(id)?;
        if concepts.is_empty() && since.is_none() {
            return Ok(None);
        }
        let now = (self.clock)();
        Ok(Some(Sky::read(topic, &concepts, now, since, practiced)))
    }

    fn mission(&mut self, topic: String, minutes: u8, mission: Mission) -> Result<Reply, Fail> {
        let sky = self.sky(&topic, None, false)?.ok_or(Fail::OutOfPlace)?;
        if !sky.missions().contains(&mission) {
            return Err(Fail::OutOfPlace);
        }
        match mission {
            Mission::Review => {
                let id = self.store.topic_id(&topic)?.ok_or(Fail::OutOfPlace)?;
                self.start_review(Some((id, topic)))
            }
            Mission::NewIdea => {
                let known = self.note_of(&topic)?;
                let plan = Plan::NewIdea {
                    concept: sky.next,
                    lit: sky.stars.into_iter().map(|star| star.name).collect(),
                };
                self.begin(topic, minutes, known, plan, None)
            }
            Mission::Challenge => {
                let ideas = sky.challenge().into_iter().map(str::to_owned).collect();
                self.begin(topic, minutes, None, Plan::Challenge(ideas), None)
            }
        }
    }

    fn begin(
        &mut self,
        topic: String,
        minutes: u8,
        known: Option<String>,
        plan: Plan,
        given: Option<Material>,
    ) -> Result<Reply, Fail> {
        self.review = None;
        self.lesson = None;
        if self.link.as_ref().is_some_and(|link| !link.fresh) {
            // A new subject starts in a clean conversation.
            self.link = None;
        }
        // A topic keeps the text it was last studied with.
        self.material = match &given {
            Some(material) => Some(material.clone()),
            None => self
                .store
                .material(&topic)?
                .and_then(|text| Material::new(&text)),
        };
        let mut event = json!({
            "event": "start",
            "topic": topic,
            "minutes": minutes,
            "where_they_stopped": known.filter(|note| !note.is_empty()),
        });
        let challenge = matches!(plan, Plan::Challenge(_));
        match plan {
            Plan::Open => {}
            Plan::NewIdea { concept, lit } => {
                event["mission"] = json!("new_idea");
                event["concept"] = json!(concept);
                event["already_lit"] = json!(lit);
            }
            Plan::Challenge(ideas) => {
                event["mission"] = json!("challenge");
                event["concepts"] = json!(ideas);
            }
        }
        let turn = self.turn(&event, |turn| match turn.kind.as_str() {
            _ if challenge => unaided(turn, true),
            "explain" | "question" => Ok(()),
            _ => Err("Start with kind explain or question.".into()),
        })?;
        let now = (self.clock)();
        let topic_id = self.store.ensure_topic(&topic, now)?;
        if let Some(material) = &given {
            self.store.set_material(topic_id, material.text())?;
        }
        let session_id = self.store.start_topic_session(topic_id, now)?;
        self.lesson = Some(Lesson {
            challenge,
            since: self.store.last_attempt_id()?,
            practiced: false,
            topic,
            topic_id,
            session_id,
            step: turn.step(),
            next: String::new(),
            pending: None,
            hints: 0,
            claimed_known: false,
            checked: false,
            revealed: Vec::new(),
        });
        self.show(turn)
    }

    fn lesson_step(&mut self, ask: Ask) -> Result<Reply, Fail> {
        let lesson = self.lesson.as_mut().ok_or(Fail::OutOfPlace)?;
        let checked = lesson.checked;
        let challenge = lesson.challenge;
        if challenge && matches!(ask, Ask::Stuck | Ask::Known) {
            return Err(Fail::OutOfPlace);
        }
        let event = match ask {
            Ask::Answer(answer) => return self.answer(answer),
            Ask::Continue => json!({"event": "continue"}),
            Ask::Stuck => json!({"event": "stuck"}),
            Ask::Known => json!({"event": "already_know"}),
            Ask::Deeper => json!({"event": "deeper"}),
            _ => return Err(Fail::OutOfPlace),
        };
        let must_ask = ask == Ask::Known;
        let turn = self.turn(&event, |turn| match turn.kind.as_str() {
            "feedback" => Err("There was no answer to give feedback on.".into()),
            "end" if !checked => Err(
                "The lesson cannot end before the learner answered one question without help. Ask it."
                    .into(),
            ),
            kind if must_ask && kind != "question" => {
                Err("Reply with one harder question that confirms they know it.".into())
            }
            "end" => Ok(()),
            _ if challenge => unaided(turn, false),
            _ => Ok(()),
        })?;
        if let Some(lesson) = &mut self.lesson {
            match ask {
                Ask::Stuck => lesson.hints += 1,
                Ask::Known => lesson.claimed_known = true,
                _ => {}
            }
        }
        self.show(turn)
    }

    fn answer(&mut self, answer: String) -> Result<Reply, Fail> {
        let lesson = self.lesson.as_ref().ok_or(Fail::OutOfPlace)?;
        let pending = lesson.pending.as_ref().ok_or(Fail::OutOfPlace)?;
        // With choices the result is known here; only free text needs judging.
        let sure = pending
            .check
            .right_choice
            .as_ref()
            .filter(|_| !lesson.step.choices.is_empty())
            .map(|right| *right == answer);
        let latency_ms = pending.asked.elapsed().as_millis() as i64;
        let event = json!({
            "event": "answer",
            "text": answer,
            "correct": sure,
            "expected": pending.check.answer,
        });
        // A known result is saved first, so stopping now does not lose it.
        if let Some(correct) = sure {
            self.save_answer(&answer, correct, latency_ms)?;
        }
        let turn = self.turn(&event, |turn| match (turn.kind.as_str(), turn.correct) {
            ("feedback", Some(said)) if sure.is_none_or(|sure| sure == said) => Ok(()),
            ("feedback", Some(_)) => Err(format!("The answer is correct: {sure:?}.")),
            _ => Err("Reply with kind feedback and set correct to true or false.".into()),
        })?;
        let correct = sure.or(turn.correct).unwrap_or(false);
        // It stays pending until it is saved, so a retry can answer it again.
        self.save_answer(&answer, correct, latency_ms)?;
        let lesson = self.lesson.as_mut().ok_or(Fail::OutOfPlace)?;
        if let Some(pending) = lesson.pending.take() {
            lesson.checked |= pending.hints == 0;
            lesson.hints = 0;
            lesson.claimed_known = false;
        }
        self.show(turn)
    }

    /// Records the answer to the open question, once.
    fn save_answer(&mut self, answer: &str, correct: bool, latency_ms: i64) -> Result<(), Fail> {
        let now = (self.clock)();
        let lesson = self.lesson.as_mut().ok_or(Fail::OutOfPlace)?;
        let Some(pending) = lesson.pending.as_mut().filter(|p| !p.saved) else {
            return Ok(());
        };
        let concept = self
            .store
            .ensure_concept(lesson.topic_id, &pending.check.concept)?;
        let item = self.store.create_item(
            concept,
            &pending.check.question,
            &pending.check.answer,
            "recall",
            now,
        )?;
        let confidence = match (correct, pending.hints, pending.claimed_known) {
            (false, ..) => 1,
            (true, 1.., _) => 2,
            (true, 0, false) => 3,
            (true, 0, true) => 4,
        };
        let attempt = NewAttempt {
            item_id: item,
            session_id: Some(lesson.session_id),
            answer: answer.into(),
            correct,
            confidence,
            hints_used: pending.hints,
            latency_ms,
            created_at: now,
        };
        record(&self.store, concept, &attempt)?;
        if !correct {
            lesson.revealed.push(Revealed::of(&pending.check));
        }
        pending.saved = true;
        lesson.practiced = true;
        Ok(())
    }

    /// Put an accepted turn on screen and keep the place on disk.
    fn show(&mut self, turn: Turn) -> Result<Reply, Fail> {
        let lesson = self.lesson.as_mut().ok_or(Fail::OutOfPlace)?;
        let mut step = turn.step();
        step.challenge = lesson.challenge;
        // A drawing next to a challenge question could give it away.
        if lesson.challenge && step.kind == Kind::Question {
            step.visual = None;
        }
        lesson.next = if turn.next.trim().is_empty() {
            step.title.clone()
        } else {
            turn.next.trim().to_owned()
        };
        lesson.step = step.clone();
        lesson.pending = turn
            .check
            .filter(|_| step.kind == Kind::Question)
            .map(|check| Pending {
                // A retry after the answer was shown counts as helped.
                hints: if lesson.revealed.iter().any(|seen| seen.gives_away(&check)) {
                    lesson.hints.max(1)
                } else {
                    lesson.hints
                },
                check,
                claimed_known: lesson.claimed_known,
                asked: Instant::now(),
                saved: false,
            });
        if step.kind == Kind::End {
            let now = (self.clock)();
            self.store
                .end_session(lesson.session_id, now, &lesson.next)?;
        } else {
            // The answer is already saved and the next step writes the place
            // again, so a failure here must not hide this step.
            let _ = self.store.note_session(lesson.session_id, &lesson.next);
        }
        if step.kind == Kind::End {
            step.sky = self.ended();
        }
        Ok(Reply::Step(step))
    }

    /// The sky to close the running lesson with. Stopping must always work, so a
    /// database problem only costs the picture.
    fn ended(&self) -> Option<Sky> {
        let lesson = self.lesson.as_ref()?;
        self.sky(&lesson.topic, Some(lesson.since), lesson.practiced)
            .ok()
            .flatten()
    }

    /// Stopping needs no agent: it always works, at once.
    fn stop(&mut self) -> Result<Reply, Fail> {
        if let Some(review) = self.review.take() {
            return Ok(self.close_review(&review, review.at));
        }
        let lesson = self.lesson.as_ref().ok_or(Fail::OutOfPlace)?;
        let now = (self.clock)();
        self.store
            .end_session(lesson.session_id, now, &lesson.next)?;
        Ok(Reply::Step(Step {
            sky: self.ended(),
            challenge: lesson.challenge,
            kind: Kind::End,
            title: "Seu lugar está guardado".into(),
            body: vec![format!("Quando voltar, começamos por: {}", lesson.next)],
            visual: None,
            choices: Vec::new(),
            path: lesson.step.path.clone(),
            at: lesson.step.at,
            review: false,
        }))
    }

    // ---- review, entirely on this computer ----

    /// One question per concept, soonest due first, up to the cap. With a topic,
    /// only that topic's concepts.
    fn due(&self, topic: Option<i64>) -> Result<Vec<DueItem>, Fail> {
        Ok(self.store.due_concepts((self.clock)(), topic, REVIEW_CAP)?)
    }

    fn start_review(&mut self, topic: Option<(i64, String)>) -> Result<Reply, Fail> {
        let queue = self.due(topic.as_ref().map(|(id, _)| *id))?;
        self.lesson = None;
        self.review = Some(Review {
            since: self.store.last_attempt_id()?,
            topic,
            queue,
            at: 0,
            written: None,
            asked: Instant::now(),
        });
        self.review_question()
    }

    fn review_question(&mut self) -> Result<Reply, Fail> {
        let review = self.review.as_mut().ok_or(Fail::OutOfPlace)?;
        let Some(item) = review.queue.get(review.at) else {
            let review = self.review.take().ok_or(Fail::OutOfPlace)?;
            return Ok(self.close_review(&review, review.queue.len()));
        };
        review.asked = Instant::now();
        Ok(review_step(
            review,
            item.question.clone(),
            vec!["Escreva o que lembrar, com as suas palavras.".into()],
            &[],
        ))
    }

    /// The end of a review, with the topic's sky when it came from one.
    fn close_review(&self, review: &Review, done: usize) -> Reply {
        let mut reply = review_end(done, review.queue.len());
        if let (Reply::Step(step), Some((_, topic))) = (&mut reply, &review.topic) {
            step.sky = self.sky(topic, Some(review.since), done > 0).ok().flatten();
        }
        reply
    }

    fn review_step(&mut self, ask: Ask) -> Result<Reply, Fail> {
        let Ask::Answer(answer) = ask else {
            return Err(Fail::OutOfPlace);
        };
        let now = (self.clock)();
        let review = self.review.as_mut().ok_or(Fail::OutOfPlace)?;
        let item = review
            .queue
            .get(review.at)
            .cloned()
            .ok_or(Fail::OutOfPlace)?;
        let Some(written) = review.written.clone() else {
            let body = vec![
                format!("Você escreveu: {answer}"),
                format!("Resposta: {}", item.expected_answer),
            ];
            review.written = Some(answer);
            return Ok(review_step(review, "Compare as duas".into(), body, &RECALL));
        };
        let recalled = RECALL
            .iter()
            .position(|choice| *choice == answer)
            .ok_or(Fail::OutOfPlace)?;
        let attempt = NewAttempt {
            item_id: item.item_id,
            session_id: None,
            answer: written,
            correct: recalled < 2,
            confidence: 3 - recalled as u8,
            hints_used: 0,
            latency_ms: review.asked.elapsed().as_millis() as i64,
            created_at: now,
        };
        record(&self.store, item.concept_id, &attempt)?;
        review.written = None;
        review.at += 1;
        self.review_question()
    }

    // ---- trouble ----

    fn explain(&mut self, fail: Fail) -> Reply {
        let (title, body) = match fail {
            Fail::Acp(AcpError::AuthRequired) => {
                self.link = None;
                self.engine = Engine::SignedOut;
                return self.home_as_is();
            }
            Fail::Acp(AcpError::NotInstalled) => {
                self.link = None;
                self.engine = Engine::Missing;
                return self.home_as_is();
            }
            Fail::Acp(AcpError::Timeout { .. }) => (
                "Demorou demais",
                "O Antigravity não respondeu. Confira a sua internet e tente de novo.".to_owned(),
            ),
            Fail::Acp(AcpError::Agent { message, .. }) => (
                "O Antigravity não conseguiu responder",
                format!("Ele disse: {}", clip(&message, 240)),
            ),
            Fail::Acp(_) | Fail::CutShort => (
                "A conversa caiu",
                "Seu lugar está guardado. Tente de novo.".to_owned(),
            ),
            Fail::Muddled => (
                "A resposta veio confusa",
                "Preferi não mostrar. Tente de novo.".to_owned(),
            ),
            Fail::Store(err) => (
                "Não consegui guardar neste computador",
                format!("Veja se há espaço no disco e tente de novo. Detalhe: {err}"),
            ),
            Fail::OutOfPlace => (
                "Isso não vale nesta tela",
                "Volte ao início e continue de lá.".to_owned(),
            ),
        };
        trouble(title, &body)
    }

    fn home_as_is(&self) -> Reply {
        Reply::Home(Home {
            engine: self.engine,
            topics: self.topics.clone(),
            materials: self.store.topics_with_material().unwrap_or_default(),
            reviews: self.due(None).map_or(0, |due| due.len()),
        })
    }
}

impl Turn {
    fn step(&self) -> Step {
        Step {
            kind: match self.kind.as_str() {
                "question" => Kind::Question,
                "feedback" => Kind::Feedback,
                "end" => Kind::End,
                _ => Kind::Explain,
            },
            title: self.title.trim().to_owned(),
            body: self.body.clone(),
            visual: self.drawn.clone(),
            choices: self.choices.clone(),
            path: self.path.clone(),
            at: self.at,
            review: false,
            challenge: false,
            sky: None,
        }
    }
}

/// The checks that do not depend on what was asked. The message goes back to
/// the agent as a correction.
fn well_formed(turn: &Turn) -> Result<(), String> {
    let blank = |text: &str| text.trim().is_empty();
    if !["explain", "question", "feedback", "end"].contains(&turn.kind.as_str()) {
        return Err("kind must be explain, question, feedback or end.".into());
    }
    if blank(&turn.title) || turn.title.chars().count() > 140 {
        return Err("title must have 1 to 140 characters.".into());
    }
    let length: usize = turn.body.iter().map(|part| part.chars().count()).sum();
    if turn.body.len() > 4 || length > 900 {
        return Err("body is too long: at most 3 short paragraphs.".into());
    }
    if turn.path.is_empty() || turn.path.len() > 8 || turn.path.iter().any(|name| blank(name)) {
        return Err("path must have 1 to 8 named parts.".into());
    }
    if turn.at >= turn.path.len() {
        return Err("at must be a position inside path, counting from 0.".into());
    }
    if turn.kind != "question" {
        return if turn.choices.is_empty() {
            Ok(())
        } else {
            Err("Only a question can have choices.".into())
        };
    }
    let Some(check) = &turn.check else {
        return Err("A question needs check.".into());
    };
    if [&check.concept, &check.question, &check.answer]
        .iter()
        .any(|text| blank(text))
    {
        return Err("check needs concept, question and answer.".into());
    }
    let distinct: HashSet<_> = turn.choices.iter().collect();
    let fits = match &check.right_choice {
        _ if turn.choices.is_empty() => true,
        Some(right) => {
            (2..=4).contains(&distinct.len())
                && distinct.len() == turn.choices.len()
                && distinct.contains(right)
        }
        None => false,
    };
    if fits {
        Ok(())
    } else {
        Err("Use 2 to 4 different choices, one of them equal to check.right_choice.".into())
    }
}

/// In a challenge the agent asks open questions and explains only in feedback:
/// no explanation screens and no choices to pick from.
fn unaided(turn: &Turn, first: bool) -> Result<(), String> {
    match turn.kind.as_str() {
        "question" if turn.choices.is_empty() => Ok(()),
        "question" => Err("This is a challenge: ask without choices.".into()),
        "feedback" if !first => Ok(()),
        _ => Err("This is a challenge: no explanations or clues. Ask a question.".into()),
    }
}

/// Store an answer together with the next review of its concept.
fn record(store: &Store, concept: i64, attempt: &NewAttempt) -> Result<(), Fail> {
    let now = attempt.created_at;
    let memory = store.concept_memory(concept)?;
    let elapsed = store
        .last_review_at(concept)?
        .map_or(0.0, |last| days_between(last, now));
    let rating = Rating::from_confidence(attempt.confidence).unwrap_or(Rating::Again);
    match next_review(memory, rating, elapsed, now) {
        Ok(next) => {
            let state = if attempt.correct {
                "review"
            } else {
                "relearning"
            };
            store.record_attempt_with_memory(attempt, &next.memory, state, next.due_at, now)?;
        }
        // An unusable memory state must not cost the learner the answer.
        Err(_) => {
            store.record_attempt(attempt)?;
        }
    }
    Ok(())
}

fn review_step(review: &Review, title: String, body: Vec<String>, choices: &[&str]) -> Reply {
    Reply::Step(Step {
        kind: Kind::Question,
        title,
        body,
        visual: None,
        choices: choices.iter().map(|choice| (*choice).to_owned()).collect(),
        path: vec!["Relembrar".into(); review.queue.len()],
        at: review.at,
        review: true,
        challenge: false,
        sky: None,
    })
}

fn review_end(done: usize, total: usize) -> Reply {
    let body = match done {
        0 => "Nada para relembrar agora.".to_owned(),
        1 => "Você relembrou 1 pergunta. A próxima vez dela já está marcada.".to_owned(),
        n => format!("Você relembrou {n} perguntas. A próxima vez de cada uma já está marcada."),
    };
    Reply::Step(Step {
        kind: Kind::End,
        title: "Por hoje é isso".into(),
        body: vec![body],
        visual: None,
        choices: Vec::new(),
        path: vec!["Relembrar".into(); total.max(1)],
        at: done.min(total.max(1) - 1),
        review: true,
        challenge: false,
        sky: None,
    })
}

fn trouble(title: &str, body: &str) -> Reply {
    Reply::Trouble(Trouble {
        title: title.into(),
        body: body.into(),
    })
}

fn clip(text: &str, limit: usize) -> String {
    let mut short: String = text.chars().take(limit).collect();
    if short.len() < text.len() {
        short.push('…');
    }
    short
}

fn absolute(path: &Path) -> Result<PathBuf, AcpError> {
    Ok(std::path::absolute(path)?)
}
