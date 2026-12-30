//! What the app remembers between frames, and how an answer comes back.

use rune::{LiveRev, TextEdit, Tx, WakeKey, Waker};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread::JoinHandle;
use std::time::Duration;
use tutor_core::lesson::{Ask, Engine, Home, Kind, Reply, Step, Topic, Trouble};
use tutor_core::material::{self, FileError, MATERIAL_LIMIT, Material};
use tutor_core::sky::Sky;
use tutor_core::visual::Art;

use crate::backdrop::Backdrop;
use crate::demo::Demo;
use crate::engine::Worker;
use crate::visual::snapped;

const REPLY: WakeKey = WakeKey::new(0x6669_6f02);
const SLOW: WakeKey = WakeKey::new(0x6669_6f03);
const FILE: WakeKey = WakeKey::new(0x6669_6f04);
/// How often to look whether a file has been read.
const FILE_BEAT: Duration = Duration::from_millis(50);
/// Seconds on the first screen before it says the wait is long.
const SLOW_AFTER: f64 = 6.0;
/// The demo answers after a beat, so the waiting state can be seen.
const DEMO_BEAT: f64 = 0.55;

/// Who answers.
enum Source {
    Demo(Demo),
    Live(Worker),
}

struct Pending {
    ask: Ask,
    /// When the demo answers. The real tutor answers when it is done.
    due: Option<f64>,
}

pub struct State {
    pub engine: Engine,
    pub step: Option<Step>,
    pub trouble: Option<Trouble>,
    /// The sky of one topic, on screen while there is no step.
    pub sky: Option<Sky>,
    /// The mission picked on it.
    pub mission: usize,
    /// Redraws the stars' light while the backdrop moves.
    pub twinkle: LiveRev,
    pub topics: Vec<Topic>,
    pub reviews: usize,
    pub topic: TextEdit,
    pub answer: TextEdit,
    /// The learner's own study text, while its field is open.
    pub material: TextEdit,
    pub material_open: bool,
    /// Why the last file gave no text.
    pub material_note: Option<&'static str>,
    /// Said when not all of the text fits in a lesson. Kept, since counting a
    /// long text on every frame is slow.
    material_cut: Option<String>,
    /// A file being read on its own thread: a disk may take its time.
    reading: Option<Receiver<Result<String, FileError>>>,
    /// Topics that already have a stored text.
    pub materials: Vec<String>,
    pub minutes: u8,
    /// Where the learner left each control of the visual.
    pub values: Vec<f64>,
    /// The open stage or idea of the visual.
    pub picked: Option<usize>,
    /// Counts page changes, so each page enters as its own element.
    pub page: u32,
    /// The last press came from the keyboard, so focus is drawn.
    keys: bool,
    /// The page that already received focus.
    focused_page: u32,
    /// Give the page focus again when the wait ends.
    refocus: bool,
    /// The first check has taken long enough to say so.
    pub slow: bool,
    checking_since: Option<f64>,
    /// The real tutor, still checking, while the demo is on screen.
    parked: Option<Worker>,
    pub backdrop: Backdrop,
    pending: Option<Pending>,
    /// What to repeat after trouble.
    failed: Option<Ask>,
    source: Source,
    waker: Option<Waker>,
}

impl State {
    /// The scripted lesson, from the first screen.
    pub fn new() -> Self {
        Self {
            engine: Engine::Missing,
            step: None,
            trouble: None,
            sky: None,
            mission: 0,
            twinkle: LiveRev::new(),
            topics: Demo::topics(),
            reviews: 0,
            topic: TextEdit::new(""),
            answer: TextEdit::new(""),
            material: TextEdit::new(""),
            material_open: false,
            material_note: None,
            material_cut: None,
            reading: None,
            materials: Vec::new(),
            minutes: 5,
            values: Vec::new(),
            picked: None,
            page: 0,
            keys: false,
            focused_page: u32::MAX,
            refocus: false,
            slow: false,
            checking_since: None,
            parked: None,
            // A window opens focused; later changes arrive through the view.
            backdrop: Backdrop::default(),
            pending: None,
            failed: None,
            source: Source::Demo(Demo::default()),
            waker: None,
        }
    }

    /// Hands the app over to the real tutor.
    pub fn go_live(&mut self, waker: Waker) {
        self.connect(Worker::spawn(waker.clone()), waker);
    }

    pub fn connect(&mut self, worker: Worker, waker: Waker) {
        self.reset(worker, waker);
        self.ask(Ask::Home);
    }

    /// The first screen, waiting on this worker.
    fn reset(&mut self, worker: Worker, waker: Waker) {
        self.source = Source::Live(worker);
        self.waker = Some(waker);
        self.engine = Engine::Checking;
        self.step = None;
        self.sky = None;
        self.trouble = None;
        self.pending = None;
        self.topics.clear();
        self.materials.clear();
        self.reviews = 0;
        self.page += 1;
    }

    pub fn is_demo(&self) -> bool {
        matches!(self.source, Source::Demo(_))
    }

    /// True when the demo was opened from the real app and can be left.
    pub fn can_go_live(&self) -> bool {
        self.is_demo() && self.waker.is_some()
    }

    /// Looks around without an account.
    pub fn try_demo(&mut self) {
        let checking = matches!(&self.pending, Some(p) if p.ask == Ask::Home);
        // A first check on its way is kept, so leaving the demo does not start it over.
        if let Source::Live(worker) =
            std::mem::replace(&mut self.source, Source::Demo(Demo::default()))
            && checking
        {
            self.parked = Some(worker);
        }
        self.pending = None;
        self.trouble = None;
        self.now(Ask::Resume(0));
    }

    pub fn leave_demo(&mut self) {
        let Some(waker) = self.waker.clone() else {
            return;
        };
        self.forget_draft();
        match self.parked.take() {
            Some(worker) => {
                self.reset(worker, waker);
                self.pending = Some(Pending {
                    ask: Ask::Home,
                    due: None,
                });
            }
            None => self.go_live(waker),
        }
    }

    /// What was typed in the example is not for a real lesson.
    fn forget_draft(&mut self) {
        self.topic = TextEdit::new("");
        self.drop_material();
    }

    /// Back to the first screen without waiting for what is on its way.
    pub fn give_up(&mut self) {
        self.ask_instead(Ask::Home);
    }

    /// Stopping works at once, even while the agent is thinking.
    pub fn stop(&mut self) {
        self.ask_instead(Ask::Stop);
    }

    /// Replaces the request on its way, if there is one.
    fn ask_instead(&mut self, ask: Ask) {
        match &self.pending {
            None => return self.ask(ask),
            Some(pending) if pending.ask == ask => return,
            Some(_) => {}
        }
        if let Source::Live(worker) = &mut self.source {
            worker.send_instead(ask.clone());
        }
        self.pending = Some(Pending { ask, due: None });
    }

    /// The app is closing. It may go away once the returned thread is done.
    pub fn close(&mut self) -> Option<JoinHandle<()>> {
        match &mut self.source {
            Source::Live(worker) => worker.close(),
            Source::Demo(_) => self.parked.as_mut().and_then(Worker::close),
        }
    }

    pub fn busy(&self) -> bool {
        self.pending.is_some()
    }

    pub fn waiting_for_sign_in(&self) -> bool {
        matches!(&self.pending, Some(p) if p.ask == Ask::SignIn) && !self.is_demo()
    }

    pub fn waiting_for_lesson(&self) -> bool {
        matches!(&self.pending, Some(p) if matches!(
            p.ask,
            Ask::Start { .. }
                | Ask::StartWith { .. }
                | Ask::Resume(_)
                | Ask::Open { .. }
                | Ask::Mission { .. }
        )) && !self.is_demo()
    }

    /// Sends one request; ignored while another is on its way, so a double press is harmless.
    pub fn ask(&mut self, ask: Ask) {
        if self.busy() {
            return;
        }
        if let Source::Live(worker) = &mut self.source {
            worker.send(ask.clone());
        }
        self.pending = Some(Pending { ask, due: None });
    }

    pub fn retry(&mut self) {
        if let Some(ask) = self.failed.clone() {
            self.ask(ask);
        }
    }

    pub fn start(&mut self) {
        let topic = self.topic.text.trim().to_owned();
        if topic.is_empty() || self.reading_file() {
            return;
        }
        let minutes = self.minutes;
        match Material::new(&self.material.text) {
            Some(material) => self.ask(Ask::StartWith {
                topic,
                minutes,
                material,
            }),
            None => self.ask(Ask::Open { topic, minutes }),
        }
    }

    /// Takes the learner's text away and closes its field.
    pub fn drop_material(&mut self) {
        self.material = TextEdit::new("");
        self.material_open = false;
        self.material_note = None;
        self.material_cut = None;
        self.reading = None;
    }

    /// Starts to read a file into the field, if the field is still there.
    pub fn load_material(&mut self, path: PathBuf) {
        if !self.material_open {
            return;
        }
        self.material_note = None;
        let (done, reading) = channel();
        std::thread::spawn(move || {
            // Nobody listens any more when the material was taken away.
            let _ = done.send(material::read_file(&path));
        });
        self.reading = Some(reading);
    }

    pub fn reading_file(&self) -> bool {
        self.reading.is_some()
    }

    /// Takes the text of the file once it has been read.
    fn receive_file(&mut self) -> bool {
        let read = match self.reading.as_ref().map(Receiver::try_recv) {
            None | Some(Err(TryRecvError::Empty)) => return false,
            Some(Ok(read)) => read,
            Some(Err(TryRecvError::Disconnected)) => Err(FileError::Unreadable),
        };
        self.reading = None;
        self.material_note = match read {
            Ok(text) => {
                self.material = TextEdit::new(&text);
                self.material_changed();
                None
            }
            Err(FileError::Unreadable) => Some("Não consegui abrir esse arquivo."),
            Err(FileError::TooBig) => Some("Esse arquivo é grande demais: o limite é 2 MB."),
            Err(FileError::NotText) => Some(
                "Não consegui ler esse arquivo como texto. Abra o arquivo, copie o texto e cole aqui.",
            ),
            Err(FileError::Empty) => Some("Esse arquivo está vazio."),
        };
        true
    }

    /// The learner typed or pasted: a file still on its way must not replace that.
    pub fn edited_material(&mut self) {
        self.reading = None;
        self.material_changed();
    }

    /// The text in the field is another one.
    fn material_changed(&mut self) {
        self.material_note = None;
        // A character takes at least one byte, so a short text needs no count.
        self.material_cut = (self.material.text.len() > MATERIAL_LIMIT)
            .then(|| Material::new(&self.material.text))
            .flatten()
            .filter(Material::is_cut)
            .map(|material| {
                format!(
                    "O texto tem {} caracteres. A aula vai usar só os primeiros {}.",
                    thousands(material.total()),
                    thousands(material.used()),
                )
            });
    }

    /// What to say when not all of the text fits in a lesson.
    pub fn material_cut(&self) -> Option<&str> {
        self.material_cut.as_deref()
    }

    /// The typed topic has a stored text, and no new one is about to replace it.
    pub fn uses_stored_material(&self) -> bool {
        let topic = self.topic.text.trim();
        self.material.text.trim().is_empty() && self.materials.iter().any(|name| name == topic)
    }

    pub fn send_answer(&mut self) {
        let answer = self.answer.text.trim().to_owned();
        if !answer.is_empty() {
            self.ask(Ask::Answer(answer));
        }
    }

    pub fn turn_control(&mut self, i: usize, value: f64) {
        let visual = self.step.as_ref().and_then(|step| step.visual.as_ref());
        let control = visual.and_then(|v| v.controls.get(i));
        if let (Some(control), Some(now)) = (control, self.values.get_mut(i)) {
            *now = snapped(control, value);
        }
    }

    /// Opens a part of the visual, or closes it when it is already open.
    pub fn pick(&mut self, i: usize) {
        self.picked = (self.picked != Some(i)).then_some(i);
    }

    /// Back to the first screen.
    pub fn leave(&mut self) {
        // A lesson that never started keeps what was typed, for the next try.
        let unstarted = self.trouble.is_some() && self.step.is_none();
        self.step = None;
        self.sky = None;
        self.trouble = None;
        if !unstarted {
            self.topic = TextEdit::new("");
            self.drop_material();
        }
        self.page += 1;
        self.ask_instead(Ask::Home);
    }

    pub fn receive(&mut self, reply: Reply) {
        let pending = self.pending.take();
        match reply {
            Reply::Home(home) => {
                let Home {
                    engine,
                    topics,
                    materials,
                    reviews,
                } = home;
                let moved = self.engine != engine
                    || self.step.is_some()
                    || self.sky.is_some()
                    || self.trouble.is_some();
                self.engine = engine;
                self.topics = topics;
                self.materials = materials;
                self.reviews = reviews;
                self.step = None;
                self.sky = None;
                self.trouble = None;
                if !moved {
                    // The same screen with fresh lists: nothing to announce,
                    // but a press that led back here gets its control again.
                    self.refocus |= pending.is_some_and(|p| p.ask != Ask::Home);
                    return;
                }
            }
            Reply::Step(step) => {
                let visual = step.visual.as_ref();
                self.values = visual.map(|v| v.start_values()).unwrap_or_default();
                // A sequence opens at its first stage; a map waits for a choice.
                self.picked = visual.and_then(|v| matches!(v.art, Art::Steps(_)).then_some(0));
                self.step = Some(step);
                self.sky = None;
                self.trouble = None;
                self.answer = TextEdit::new("");
            }
            Reply::Sky(sky) => {
                self.sky = Some(sky);
                self.mission = 0;
                self.step = None;
                self.trouble = None;
            }
            // What was typed stays, for the next try.
            Reply::Trouble(trouble) => {
                self.trouble = Some(trouble);
                self.failed = pending.map(|p| p.ask);
            }
        }
        self.page += 1;
        self.backdrop.pulse();
    }

    /// A press that may move to another page. `keys` says it came from the keyboard.
    pub fn pressed(&mut self, keys: bool) {
        self.keys = keys;
        self.refocus = false;
    }

    /// The pressed control is about to go away or be disabled by the wait it
    /// started, so focus is put somewhere a repeated Enter does nothing.
    pub fn waits(&self, tx: &mut Tx) {
        if self.busy() {
            tx.focus("title", self.keys);
        }
    }

    /// The wait was cancelled, maybe onto the same page: focus it when it ends.
    pub fn refocus_later(&mut self) {
        self.refocus = true;
    }

    /// Where focus goes when a page appears. Never on an answer to a question.
    fn focus_target(&self) -> String {
        let sky = self
            .step
            .as_ref()
            .map_or(self.sky.as_ref(), |s| s.sky.as_ref());
        let key = match (&self.trouble, &self.step, self.engine) {
            (Some(_), ..) if self.busy() => "title",
            (Some(_), ..) => "retry",
            _ if let Some(sky) = sky => {
                if self.step.is_none() {
                    let last = sky.missions().len().saturating_sub(1);
                    return format!("mission-{}", self.mission.min(last));
                }
                // Not on "light-next": one Enter too many would start a lesson.
                "leave"
            }
            (_, Some(step), _) => match step.kind {
                Kind::Question if step.choices.is_empty() => "answer",
                Kind::Question => "title",
                Kind::End => "leave",
                Kind::Explain | Kind::Feedback => "continue",
            },
            (_, _, Engine::Ready) => "topic",
            (_, _, Engine::Checking) => "title",
            _ if self.busy() => "title",
            _ => "next",
        };
        key.to_owned()
    }

    /// Skips the wait: scenes and tests.
    pub fn now(&mut self, ask: Ask) {
        if let Source::Demo(demo) = &mut self.source {
            let reply = demo.reply(ask);
            self.receive(reply);
        }
    }
}

/// 40000 as "40.000".
fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(digit);
    }
    out
}

pub fn poll(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    let mut changed = s.receive_file();
    if s.reading_file() {
        tx.wake_after_key(FILE, FILE_BEAT);
    }
    if let Some(pending) = &mut s.pending {
        if let Source::Live(worker) = &s.source {
            if let Some(reply) = worker.receive() {
                s.receive(reply);
                changed = true;
            }
        } else {
            let due = *pending.due.get_or_insert(now + DEMO_BEAT);
            if now >= due {
                let ask = pending.ask.clone();
                s.now(ask);
                changed = true;
            } else {
                tx.wake_after_key(REPLY, Duration::from_secs_f64(due - now));
            }
        }
    }
    if s.focused_page != s.page {
        s.focused_page = s.page;
        s.refocus = false;
        tx.focus(s.focus_target(), s.keys);
        changed = true;
    } else if s.refocus && !s.busy() {
        s.refocus = false;
        tx.focus(s.focus_target(), s.keys);
        changed = true;
    }
    if !s.is_demo() && s.engine == Engine::Checking && s.trouble.is_none() {
        let since = *s.checking_since.get_or_insert(now);
        let left = since + SLOW_AFTER - now;
        if left > 0.0 {
            tx.wake_after_key(SLOW, Duration::from_secs_f64(left));
        } else if !s.slow {
            s.slow = true;
            changed = true;
        }
    } else {
        s.checking_since = None;
        s.slow = false;
    }
    // The sky is looked at, not read: the threads keep drifting behind it. At
    // the end of a session they glide on for a moment, then rest.
    let closing = s.step.as_ref().is_some_and(|step| step.sky.is_some());
    let sky = s.sky.is_some() || closing;
    let reading = s.step.is_some() && !sky;
    let lingering = s.backdrop.linger(closing, now);
    let flowing = if closing { lingering } else { !reading } || s.busy();
    s.backdrop.calm = sky && s.trouble.is_none();
    if s.backdrop.tick(now, flowing, reading, tx) && sky {
        s.twinkle.bump();
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_wins_over_a_file_still_being_read() {
        let mut s = State::new();
        s.material_open = true;
        let (done, reading) = channel();
        s.reading = Some(reading);
        s.material = TextEdit::new("Meu texto.");
        s.edited_material();
        assert!(done.send(Ok("O arquivo.".into())).is_err());
        assert!(!s.receive_file());
        assert_eq!(s.material.text, "Meu texto.");
    }
}
