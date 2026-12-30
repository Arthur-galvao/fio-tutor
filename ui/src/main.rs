#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod backdrop;
mod demo;
mod engine;
mod look;
mod sky;
mod state;
mod view;
mod visual;

use demo::Demo;
use rune::{App, AppSpec, ColorScheme, Waker};
use state::State;
use std::time::Duration;
use tutor_core::lesson::{Ask, Engine, Reply, Trouble};
use tutor_core::sky::{Sky, Star};

fn ready(s: &mut State) {
    s.now(Ask::Home);
}

/// A real window talks to the real tutor. `FIO_DEMO=1` keeps the scripted one.
fn setup(s: &mut State, waker: Waker) {
    if std::env::var_os("FIO_DEMO").is_none() {
        s.go_live(waker);
    }
}

fn at(s: &mut State, ask: Ask) {
    ready(s);
    s.now(Ask::Resume(0));
    s.now(ask);
}

/// The example sky, changed to show one of its other shapes.
fn sky(s: &mut State, change: impl FnOnce(&mut Sky)) {
    ready(s);
    let mut sky = Demo::guitar_sky();
    change(&mut sky);
    s.receive(Reply::Sky(sky));
}

/// The end of the example lesson over a changed sky.
fn closing(s: &mut State, change: impl FnOnce(&mut Sky)) {
    ready(s);
    s.now(Ask::Resume(1));
    s.now(Ask::Stop);
    if let Some(sky) = s.step.as_mut().and_then(|step| step.sky.as_mut()) {
        change(sky);
    }
}

/// The feedback for one answer in one of the example lessons.
fn after(s: &mut State, lesson: usize, ask: Ask, answer: &str) {
    ready(s);
    s.now(Ask::Resume(lesson));
    s.now(ask);
    s.now(Ask::Answer(answer.into()));
}

fn main() {
    // Matches fio-tutor.desktop, so Linux docks show the right name and icon.
    rune::set_app_id("fio-tutor");
    App::new(AppSpec::<State> {
        min_size: Some((420.0, 480.0)),
        scenes: &[
            ("install", |_| {}),
            ("sign-in", |s| s.engine = Engine::SignedOut),
            ("start", ready),
            ("material", |s| {
                ready(s);
                s.topic = rune::TextEdit::new("Violão");
                s.materials = vec!["Violão".into()];
                s.material_open = true;
            }),
            ("explain", |s| {
                ready(s);
                s.now(Ask::Resume(0));
            }),
            ("choices", |s| at(s, Ask::Continue)),
            ("answer", |s| at(s, Ask::Stuck)),
            ("feedback", |s| at(s, Ask::Answer("R$ 120".into()))),
            ("end", |s| at(s, Ask::Stop)),
            ("sky", |s| sky(s, |_| {})),
            ("sky-one", |s| {
                sky(s, |sky| {
                    sky.stars.truncate(1);
                    sky.due.clear();
                })
            }),
            ("sky-many", |s| {
                sky(s, |sky| {
                    sky.stars = (1..=34)
                        .map(|i| Star {
                            name: format!("Passagem entre acordes com pestana número {i}"),
                            due: i % 9 == 0,
                            fresh: false,
                        })
                        .collect();
                })
            }),
            ("sky-end", |s| closing(s, |_| {})),
            ("sky-end-none", |s| {
                closing(s, |sky| {
                    sky.stars.clear();
                    sky.due.clear();
                })
            }),
            ("bars", |s| after(s, 0, Ask::Known, "R$ 242")),
            ("cycle", |s| {
                ready(s);
                s.now(Ask::Review);
                s.now(Ask::Answer("R$ 121".into()));
            }),
            ("stages", |s| {
                ready(s);
                s.now(Ask::Resume(1));
            }),
            ("chord", |s| {
                after(s, 1, Ask::Known, "A sexta, a mais grossa")
            }),
            ("table", |s| after(s, 1, Ask::Deeper, "Devagar")),
            ("trouble", |s| {
                at(s, Ask::Stuck);
                s.receive(Reply::Trouble(Trouble {
                    title: "Demorou demais".into(),
                    body: "O Antigravity não respondeu. Confira a sua internet e tente de novo."
                        .into(),
                }));
            }),
        ],
        poll: Some(state::poll),
        setup: Some(setup),
        ..AppSpec::new("Fio", (980.0, 760.0), State::new, view::view)
    })
    // Longer than the grace the agent gets to end by itself.
    .on_quit_cleanup(Duration::from_secs(5), |s, cleanup, _| {
        let closing = s.close();
        std::thread::spawn(move || {
            if let Some(thread) = closing {
                let _ = thread.join();
            }
            cleanup.finish();
        });
    })
    .color_scheme(ColorScheme::Dark)
    .ambient_fps(30.0)
    .unfocused_fps(10.0)
    .run();
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Key, KeyEvent, Mods, Runtime};
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Instant;
    use tutor_core::acp::AcpConfig;
    use tutor_core::agy::AgyError;
    use tutor_core::lesson::{Home, Kind, Trouble};
    use tutor_core::store::Store;
    use tutor_core::tutor::{Agent, Tutor, system_clock};

    fn app() -> Runtime<State> {
        sized(980.0, 760.0)
    }

    fn sized(width: f32, height: f32) -> Runtime<State> {
        let app = App::new(AppSpec::<State> {
            poll: Some(state::poll),
            ..AppSpec::new("Fio", (980.0, 760.0), State::new, view::view)
        });
        let mut rt = app.headless_runtime(
            (width, height),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        settle(&mut rt);
        rt
    }

    fn settle(rt: &mut Runtime<State>) {
        for _ in 0..90 {
            rt.frame(1.0 / 60.0);
        }
    }

    fn press(rt: &mut Runtime<State>, key: &str) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("{key} is on screen"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        settle(rt);
    }

    fn kind(rt: &Runtime<State>) -> Option<Kind> {
        rt.state.step.as_ref().map(|s| s.kind)
    }

    fn focused(rt: &Runtime<State>) -> Option<String> {
        rt.elements()
            .into_iter()
            .find(|e| e.focused)
            .and_then(|e| e.key.map(|k| k.to_string()))
    }

    fn plain(key: Key) -> KeyEvent {
        KeyEvent {
            key,
            mods: Mods::default(),
        }
    }

    /// Enter on the focused control, then the demo's beat.
    fn enter(rt: &mut Runtime<State>) {
        rt.key(plain(Key::Enter));
        rt.key_up(plain(Key::Enter));
        settle(rt);
    }

    fn tab(rt: &mut Runtime<State>) {
        rt.key(plain(Key::Tab));
        rt.frame(0.0);
    }

    #[test]
    fn every_new_page_puts_focus_where_the_next_step_is() {
        let mut rt = app();
        assert_eq!(focused(&rt).as_deref(), Some("next"));
        enter(&mut rt);
        assert_eq!(focused(&rt).as_deref(), Some("next"));
        enter(&mut rt);
        assert_eq!(focused(&rt).as_deref(), Some("topic"));
        press(&mut rt, "topic-0");
        assert_eq!(focused(&rt).as_deref(), Some("continue"));
        enter(&mut rt);
        // A question: nothing that answers, and one Tab to the first choice.
        assert_eq!(kind(&rt), Some(Kind::Question));
        assert_eq!(focused(&rt).as_deref(), Some("title"));
        enter(&mut rt);
        assert_eq!(kind(&rt), Some(Kind::Question));
        tab(&mut rt);
        assert_eq!(focused(&rt).as_deref(), Some("choice-0"));
        enter(&mut rt);
        assert_eq!(focused(&rt).as_deref(), Some("continue"));
        enter(&mut rt);
        assert_eq!(kind(&rt), Some(Kind::End));
        assert_eq!(focused(&rt).as_deref(), Some("leave"));
    }

    #[test]
    fn a_typed_question_focuses_its_field() {
        let mut rt = app();
        press(&mut rt, "next");
        press(&mut rt, "next");
        press(&mut rt, "topic-1");
        press(&mut rt, "mission-2");
        press(&mut rt, "begin");
        assert!(rt.state.step.as_ref().unwrap().choices.is_empty());
        assert_eq!(focused(&rt).as_deref(), Some("answer"));
    }

    #[test]
    fn a_sky_focuses_the_picked_mission() {
        let mut rt = app();
        press(&mut rt, "next");
        press(&mut rt, "next");
        press(&mut rt, "topic-1");
        assert_eq!(focused(&rt).as_deref(), Some("mission-0"));
    }

    #[test]
    fn focus_follows_a_sign_in_that_is_cancelled() {
        let (mut rt, dir, _) = live("auth_stall");
        assert_eq!(focused(&rt).as_deref(), Some("next"));
        enter(&mut rt);
        // An Enter too many does not cancel the sign-in it just opened.
        enter(&mut rt);
        assert!(rt.state.waiting_for_sign_in());
        press(&mut rt, "give-up");
        wait(&mut rt);
        settle(&mut rt);
        assert_eq!(focused(&rt).as_deref(), Some("next"));
        rt.state.close().expect("the worker runs").join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_retried_sign_in_can_be_cancelled() {
        let (mut rt, dir, _) = live("auth_stall");
        enter(&mut rt);
        rt.state.receive(Reply::Trouble(Trouble {
            title: "Demorou".into(),
            body: "Tente de novo.".into(),
        }));
        settle(&mut rt);
        assert_eq!(focused(&rt).as_deref(), Some("retry"));
        enter(&mut rt);
        assert!(rt.state.waiting_for_sign_in());
        press(&mut rt, "give-up");
        wait(&mut rt);
        settle(&mut rt);
        assert_eq!(focused(&rt).as_deref(), Some("next"));
        rt.state.close().expect("the worker runs").join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_refused_sign_in_gives_the_button_its_focus_back() {
        let mut rt = app();
        rt.state.engine = Engine::SignedOut;
        settle(&mut rt);
        rt.state.ask(Ask::SignIn);
        tab(&mut rt);
        assert_ne!(focused(&rt).as_deref(), Some("next"));
        rt.state.receive(Reply::Home(Home {
            engine: Engine::SignedOut,
            topics: Vec::new(),
            materials: Vec::new(),
            reviews: 0,
        }));
        settle(&mut rt);
        assert_eq!(focused(&rt).as_deref(), Some("next"));
    }

    #[test]
    fn the_end_of_a_sky_session_does_not_focus_a_new_lesson() {
        let mut rt = app();
        rt.state.engine = Engine::Ready;
        rt.state.now(Ask::Resume(1));
        rt.state.now(Ask::Stop);
        settle(&mut rt);
        assert!(rt.find("light-next").is_some());
        assert_eq!(focused(&rt).as_deref(), Some("leave"));
    }

    #[test]
    fn choices_come_before_the_visual_on_a_narrow_window() {
        let mut rt = sized(440.0, 900.0);
        rt.state.engine = Engine::Ready;
        rt.state.now(Ask::Resume(0));
        let visual = rt.state.step.as_ref().unwrap().visual.clone();
        rt.state.now(Ask::Continue);
        rt.state.step.as_mut().unwrap().visual = visual;
        rt.state.values = vec![10.0];
        settle(&mut rt);
        assert_eq!(focused(&rt).as_deref(), Some("title"));
        assert!(rt.find("control-0").is_some());
        tab(&mut rt);
        assert_eq!(focused(&rt).as_deref(), Some("choice-0"));
    }

    #[test]
    fn tab_goes_through_the_page_then_help_then_the_top_bar() {
        let mut rt = app();
        rt.state.ask(Ask::Resume(0));
        settle(&mut rt);
        let mut order = vec![focused(&rt).unwrap()];
        for _ in 0..12 {
            tab(&mut rt);
            order.push(focused(&rt).unwrap_or_default());
        }
        let at = |key: &str| {
            order
                .iter()
                .position(|k| k == key)
                .unwrap_or_else(|| panic!("{key} in {order:?}"))
        };
        assert!(at("continue") < at("stuck"), "{order:?}");
        assert!(at("stop") < at("pause-backdrop"), "{order:?}");
    }

    #[test]
    fn focus_stays_put_while_the_page_does_not_change() {
        let mut rt = app();
        press(&mut rt, "next");
        press(&mut rt, "next");
        tab(&mut rt);
        let moved = focused(&rt);
        assert_ne!(moved.as_deref(), Some("topic"));
        settle(&mut rt);
        assert_eq!(focused(&rt), moved);
    }

    #[test]
    fn a_held_enter_does_not_run_through_pages() {
        // Install and sign-in share a button: held Enter must stop at the first.
        let mut rt = app();
        let held = plain(Key::Enter);
        rt.key(held.clone());
        settle(&mut rt);
        let page = rt.state.page;
        assert_eq!(focused(&rt).as_deref(), Some("next"));
        for _ in 0..20 {
            rt.repeat_key(held.clone());
            settle(&mut rt);
        }
        assert_eq!(rt.state.page, page);
        rt.key_up(held);

        enter(&mut rt);
        press(&mut rt, "topic-0");
        let enter_key = plain(Key::Enter);
        rt.key(enter_key.clone());
        settle(&mut rt);
        assert_eq!(kind(&rt), Some(Kind::Question));
        let page = rt.state.page;
        for _ in 0..20 {
            rt.repeat_key(enter_key.clone());
            settle(&mut rt);
        }
        assert_eq!(rt.state.page, page);
    }

    #[test]
    fn the_ring_shows_for_the_keyboard_only() {
        let ring = |rt: &Runtime<State>| {
            rt.elements()
                .into_iter()
                .find(|e| e.focused)
                .is_some_and(|e| e.focus_visible)
        };
        let mut rt = app();
        press(&mut rt, "next");
        assert!(!ring(&rt));
        enter(&mut rt);
        assert!(ring(&rt));
    }

    #[test]
    fn a_slow_first_check_says_so_and_offers_the_example() {
        let opened = Arc::new(AtomicUsize::new(0));
        let count = opened.clone();
        let (release, held) = std::sync::mpsc::channel::<()>();
        let worker = engine::Worker::with(Arc::new(|| {}), move || -> Option<Tutor<Absent>> {
            count.fetch_add(1, Ordering::SeqCst);
            let _ = held.recv();
            None
        });
        let mut rt = app();
        rt.state.connect(worker, Arc::new(|| {}));
        settle(&mut rt);
        assert!(rt.find("try-demo").is_none());
        for _ in 0..4 {
            settle(&mut rt);
        }
        assert!(rt.state.slow);
        assert_eq!(focused(&rt).as_deref(), Some("title"));
        press(&mut rt, "try-demo");
        assert!(rt.state.is_demo());
        press(&mut rt, "leave-demo");
        assert_eq!(rt.state.engine, Engine::Checking);
        drop(release);
        let since = Instant::now();
        while rt.state.trouble.is_none() && since.elapsed().as_secs() < 10 {
            std::thread::sleep(std::time::Duration::from_millis(5));
            rt.frame(1.0 / 60.0);
        }
        assert!(rt.state.trouble.is_some());
        assert_eq!(opened.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn a_newcomer_gets_from_install_to_the_end_of_a_lesson() {
        let mut rt = app();
        press(&mut rt, "next");
        press(&mut rt, "next");
        assert_eq!(rt.state.engine, Engine::Ready);
        press(&mut rt, "topic-0");
        assert_eq!(kind(&rt), Some(Kind::Explain));
        press(&mut rt, "continue");
        assert_eq!(kind(&rt), Some(Kind::Question));
        press(&mut rt, "choice-1");
        assert_eq!(rt.state.step.as_ref().unwrap().title, "Isso mesmo");
        press(&mut rt, "continue");
        assert_eq!(kind(&rt), Some(Kind::End));
        press(&mut rt, "leave");
        assert_eq!(kind(&rt), None);
    }

    #[test]
    fn a_visual_answers_to_the_mouse_and_to_the_keyboard() {
        let mut rt = app();
        let go = |rt: &mut Runtime<State>, ask| {
            rt.state.ask(ask);
            settle(rt);
        };
        go(&mut rt, Ask::Resume(0));
        assert_eq!(rt.state.values, [10.0]);
        // The middle of 1 to 15.
        press(&mut rt, "control-0");
        assert_eq!(rt.state.values, [8.0]);
        let (x, y) = rt.find("control-0").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_move(x + 2_000.0, y);
        rt.pointer_up(x + 2_000.0, y);
        settle(&mut rt);
        assert_eq!(rt.state.values, [15.0], "stops at the end of the track");
        rt.key(KeyEvent {
            key: Key::Left,
            mods: Mods::default(),
        });
        settle(&mut rt);
        assert_eq!(rt.state.values, [14.0]);
        rt.state.turn_control(0, 7.4);
        assert_eq!(rt.state.values, [7.0]);
        rt.state.turn_control(9, 1.0);
        assert_eq!(rt.state.values, [7.0], "there is no such control");

        go(&mut rt, Ask::Resume(1));
        assert_eq!(rt.state.picked, Some(0));
        press(&mut rt, "stage-2");
        assert_eq!(rt.state.picked, Some(2));

        go(&mut rt, Ask::Review);
        go(&mut rt, Ask::Answer("R$ 121".into()));
        assert_eq!(rt.state.picked, None);
        press(&mut rt, "node-1");
        assert_eq!(rt.state.picked, Some(1));
        press(&mut rt, "node-1");
        assert_eq!(rt.state.picked, None);
    }

    /// The size of the drawing that carries this label.
    fn drawn(rt: &Runtime<State>, label: &str) -> [f32; 2] {
        let mut all = rt.elements().into_iter();
        let found = all
            .find(|e| e.role != "text" && e.label.as_deref().is_some_and(|l| l.starts_with(label)));
        let rect = found.unwrap_or_else(|| panic!("no {label}")).rect;
        [rect[2], rect[3]]
    }

    #[test]
    fn a_scene_takes_up_room_at_every_width() {
        for width in [980.0, 760.0, 430.0] {
            let mut rt = sized(width, 820.0);
            for ask in [
                Ask::Resume(1),
                Ask::Known,
                Ask::Answer("A sexta, a mais grossa".into()),
            ] {
                rt.state.ask(ask);
                settle(&mut rt);
            }
            let [w, h] = drawn(&rt, "O Dó aberto");
            assert!(w > 200.0 && h > 100.0, "{width}: {w}x{h}");
        }
    }

    #[test]
    fn an_open_stage_reads_its_explanation() {
        let mut rt = app();
        rt.state.ask(Ask::Resume(1));
        settle(&mut rt);
        let name = |rt: &Runtime<State>, key: &str| {
            let stage = rt.elements().into_iter();
            let mut stage = stage.filter(|e| e.key.as_deref() == Some(key));
            stage.next().unwrap().accessible_name.unwrap_or_default()
        };
        assert!(name(&rt, "stage-0").contains("Os dedos seguram o Sol"));
        assert!(!name(&rt, "stage-1").contains("Solte os dedos"));
    }

    struct Scripted {
        program: PathBuf,
        dir: PathBuf,
        scenario: &'static str,
    }

    impl Agent for Scripted {
        fn find(&self) -> Option<AcpConfig> {
            let mut config = AcpConfig::new(&self.program, self.dir.join("agent"));
            config
                .env
                .push(("MOCK_ACP_SCENARIO".into(), self.scenario.into()));
            Some(config)
        }

        fn install(&self) -> Result<(), AgyError> {
            Ok(())
        }
    }

    /// The scripted agent belongs to the core crate, so Cargo does not build it for us.
    fn scripted_agent() -> PathBuf {
        let core = Path::new(env!("CARGO_MANIFEST_DIR")).join("../core");
        let built = Command::new(env!("CARGO"))
            .args([
                "build",
                "--quiet",
                "--bin",
                "mock-acp-agent",
                "--target-dir",
            ])
            .arg(core.join("target"))
            .arg("--manifest-path")
            .arg(core.join("Cargo.toml"))
            .status()
            .unwrap();
        assert!(built.success());
        core.join("target/debug")
            .join(format!("mock-acp-agent{}", std::env::consts::EXE_SUFFIX))
    }

    /// Runs frames until the worker has answered.
    fn wait(rt: &mut Runtime<State>) {
        let start = Instant::now();
        while rt.state.busy() {
            assert!(start.elapsed() < Duration::from_secs(30), "no answer");
            std::thread::sleep(Duration::from_millis(5));
            rt.frame(1.0 / 60.0);
        }
        settle(rt);
    }

    /// The window, the worker thread and an agent process together.
    fn live(scenario: &'static str) -> (Runtime<State>, PathBuf, Arc<AtomicUsize>) {
        // Tests run side by side, so each one gets its own folder.
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let number = NEXT.fetch_add(1, Ordering::SeqCst);
        let dir =
            std::env::temp_dir().join(format!("fio-{scenario}-{}-{number}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (program, folder) = (scripted_agent(), dir.clone());
        let wakes = Arc::new(AtomicUsize::new(0));
        let count = wakes.clone();
        let waker: Waker = Arc::new(move || {
            count.fetch_add(1, Ordering::SeqCst);
        });
        let worker = engine::Worker::with(waker.clone(), move || {
            let agent = Scripted {
                program: program.clone(),
                dir: folder.clone(),
                scenario,
            };
            let store = Store::open(folder.join("fio.db")).ok()?;
            Some(Tutor::new(agent, store, system_clock))
        });
        let mut rt = app();
        rt.state.connect(worker, waker);
        wait(&mut rt);
        (rt, dir, wakes)
    }

    #[test]
    fn stopping_works_while_the_agent_is_thinking() {
        let (mut rt, dir, _) = live("lesson_stall");
        press(&mut rt, "topic");
        rt.ime(rune::Ime::Commit("Juros".into()));
        settle(&mut rt);
        press(&mut rt, "start");
        wait(&mut rt);
        press(&mut rt, "continue");
        wait(&mut rt);
        press(&mut rt, "choice-0");
        assert!(rt.state.busy(), "the agent never answers this");
        let start = Instant::now();
        press(&mut rt, "stop");
        wait(&mut rt);
        assert!(start.elapsed() < Duration::from_secs(8));
        assert_eq!(kind(&rt), Some(Kind::End));
        assert!(rt.state.trouble.is_none());
        rt.state.close().expect("the worker runs").join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Counts how often it is looked for; never found, so nothing is launched.
    struct Absent(Arc<AtomicUsize>);

    impl Agent for Absent {
        fn find(&self) -> Option<AcpConfig> {
            self.0.fetch_add(1, Ordering::SeqCst);
            None
        }

        fn install(&self) -> Result<(), AgyError> {
            Ok(())
        }
    }

    #[test]
    fn requests_in_line_are_not_served_after_closing() {
        let finds = Arc::new(AtomicUsize::new(0));
        let seen = finds.clone();
        let (opened, wait_opened) = std::sync::mpsc::channel();
        let (go, wait_go) = std::sync::mpsc::channel::<()>();
        let mut worker = engine::Worker::with(Arc::new(|| {}), move || {
            opened.send(()).unwrap();
            wait_go.recv().unwrap();
            let store = Store::open(":memory:").ok()?;
            Some(Tutor::new(Absent(seen.clone()), store, system_clock))
        });
        worker.send(Ask::Home);
        wait_opened.recv().unwrap();
        worker.send_instead(Ask::Home);
        let thread = worker.close().unwrap();
        go.send(()).unwrap();
        thread.join().unwrap();
        assert_eq!(finds.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn a_sign_in_can_be_cancelled() {
        let (mut rt, dir, _) = live("auth_stall");
        assert_eq!(rt.state.engine, Engine::SignedOut);
        press(&mut rt, "next");
        assert!(rt.state.waiting_for_sign_in());
        press(&mut rt, "give-up");
        wait(&mut rt);
        assert_eq!(rt.state.engine, Engine::SignedOut);
        assert!(rt.state.trouble.is_none());
        rt.state.close().expect("the worker runs").join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_live_lesson_survives_a_crash_of_the_agent() {
        let (mut rt, dir, wakes) = live("lesson_crash");
        assert_eq!(rt.state.engine, Engine::Ready);
        press(&mut rt, "topic");
        rt.ime(rune::Ime::Commit("Juros".into()));
        settle(&mut rt);
        press(&mut rt, "start");
        wait(&mut rt);
        let trouble = rt.state.trouble.as_ref().map(|t| &t.title);
        assert_eq!(kind(&rt), Some(Kind::Explain), "{trouble:?}");
        press(&mut rt, "continue");
        wait(&mut rt);
        assert!(rt.state.trouble.is_some(), "the agent crashed");
        press(&mut rt, "retry");
        wait(&mut rt);
        assert_eq!(kind(&rt), Some(Kind::Question));
        rt.state.ask(Ask::Stop);
        wait(&mut rt);
        press(&mut rt, "leave");
        wait(&mut rt);
        assert_eq!(rt.state.topics[0].name, "Juros");
        assert!(
            wakes.load(Ordering::SeqCst) >= 6,
            "each answer wakes the window"
        );
        drop(rt);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_empty_topic_does_not_start() {
        let mut rt = app();
        rt.state.engine = Engine::Ready;
        rt.state.start();
        assert!(!rt.state.busy());
        rt.state.topic = rune::TextEdit::new("  violão ");
        rt.state.start();
        assert!(rt.state.busy());
    }

    #[test]
    fn a_second_press_while_waiting_changes_nothing() {
        let mut s = State::new();
        s.ask(Ask::Resume(0));
        s.ask(Ask::Stop);
        assert!(s.busy());
        assert!(s.step.is_none());
    }

    #[test]
    fn a_known_topic_opens_its_sky_and_its_missions_start_from_there() {
        let mut rt = app();
        press(&mut rt, "next");
        press(&mut rt, "next");
        press(&mut rt, "topic-1");
        assert_eq!(rt.state.sky.as_ref().unwrap().stars.len(), 7);
        assert!(rt.find("star-0").is_some() && rt.find("next-star").is_some());
        press(&mut rt, "mission-2");
        assert_eq!(rt.state.mission, 2);
        press(&mut rt, "begin");
        let step = rt.state.step.as_ref().unwrap();
        assert!(step.challenge && step.choices.is_empty());
        assert!(rt.find("stuck").is_none(), "no clues in a challenge");
        press(&mut rt, "stop");
        assert!(rt.state.step.as_ref().unwrap().sky.is_some());
        press(&mut rt, "light-next");
        assert_eq!(kind(&rt), Some(Kind::Explain));
        press(&mut rt, "stop");
        press(&mut rt, "leave");
        assert!(rt.state.sky.is_none() && rt.state.step.is_none());
    }

    #[test]
    fn the_end_of_a_session_comes_to_rest() {
        let mut rt = app();
        press(&mut rt, "next");
        press(&mut rt, "next");
        press(&mut rt, "topic-1");
        press(&mut rt, "begin");
        press(&mut rt, "stop");
        assert!(rt.state.step.as_ref().unwrap().sky.is_some());
        let clock = rt.state.backdrop.clock();
        let before = clock.get();
        settle(&mut rt);
        assert!(clock.get() > before, "still gliding at first");
        for _ in 0..4 {
            settle(&mut rt);
        }
        let rest = clock.get();
        settle(&mut rt);
        assert_eq!(clock.get(), rest);
    }

    #[test]
    fn the_sky_leads_back_to_the_start() {
        let mut rt = sized(420.0, 480.0);
        rt.state.ask(Ask::Home);
        settle(&mut rt);
        rt.state.ask(Ask::Open {
            topic: "Violão".into(),
            minutes: 5,
        });
        settle(&mut rt);
        let name = rt.elements().into_iter();
        let mut named = name.filter(|e| e.key.as_deref() == Some("star-1"));
        let said = named.next().unwrap().accessible_name.unwrap_or_default();
        assert!(said.contains("Postura da mão, vale revisar"), "{said}");
        press(&mut rt, "home");
        assert!(rt.state.sky.is_none());
    }

    /// The demo's page where the person says what they want to learn.
    fn topic_page() -> Runtime<State> {
        let mut rt = app();
        press(&mut rt, "next");
        press(&mut rt, "next");
        rt
    }

    #[test]
    fn own_material_stays_out_of_the_way_until_asked_for() {
        let mut rt = topic_page();
        assert!(rt.find("material").is_none());
        assert!(rt.find("open-file").is_none());
        assert_eq!(focused(&rt).as_deref(), Some("topic"));
        press(&mut rt, "use-material");
        assert_eq!(focused(&rt).as_deref(), Some("material"));
        assert!(rt.find("open-file").is_some());
        rt.ime(rune::Ime::Commit("A mitose.".into()));
        settle(&mut rt);
        assert_eq!(rt.state.material.text, "A mitose.");
        // Return is a new line here, not the start of the lesson.
        enter(&mut rt);
        assert!(rt.state.step.is_none());
        press(&mut rt, "drop-material");
        assert!(rt.find("material").is_none());
        assert_eq!(rt.state.material.text, "");
        assert_eq!(focused(&rt).as_deref(), Some("use-material"));
    }

    #[test]
    fn the_keyboard_reaches_own_material() {
        let mut rt = topic_page();
        for _ in 0..12 {
            if focused(&rt).as_deref() == Some("use-material") {
                break;
            }
            tab(&mut rt);
        }
        assert_eq!(focused(&rt).as_deref(), Some("use-material"));
        enter(&mut rt);
        assert_eq!(focused(&rt).as_deref(), Some("material"));
    }

    #[test]
    fn a_text_that_does_not_fit_is_said_so() {
        let mut rt = topic_page();
        press(&mut rt, "use-material");
        assert_eq!(rt.state.material_cut(), None);
        rt.ime(rune::Ime::Commit("palavra ".repeat(6_000)));
        settle(&mut rt);
        let notice = rt.state.material_cut().unwrap();
        assert_eq!(
            notice,
            "O texto tem 47.999 caracteres. A aula vai usar só os primeiros 39.999."
        );
        let on_screen = rt.elements().into_iter().any(|e| {
            e.accessible_name
                .or(e.label)
                .is_some_and(|said| said.contains("47.999"))
        });
        assert!(on_screen);
    }

    /// Runs frames until the file has been read.
    fn read(rt: &mut Runtime<State>) {
        let start = Instant::now();
        while rt.state.reading_file() {
            assert!(start.elapsed() < Duration::from_secs(30), "no file");
            std::thread::sleep(Duration::from_millis(5));
            rt.frame(1.0 / 60.0);
        }
        settle(rt);
    }

    #[test]
    fn a_file_still_being_read_holds_the_lesson_and_can_be_dropped() {
        let mut rt = topic_page();
        press(&mut rt, "topic");
        rt.ime(rune::Ime::Commit("Juros".into()));
        press(&mut rt, "use-material");
        rt.state
            .load_material(std::env::temp_dir().join("fio-no-such-file.txt"));
        rt.state.start();
        assert!(!rt.state.busy(), "the lesson would start without the text");
        rt.state.drop_material();
        assert!(!rt.state.reading_file());
        rt.state.start();
        assert!(rt.state.busy());
    }

    #[test]
    fn what_was_typed_in_the_example_does_not_reach_a_real_lesson() {
        let (mut rt, dir, _) = live("lesson");
        // Opened during a check, the example keeps the worker for later.
        rt.state.ask(Ask::Home);
        rt.state.try_demo();
        rt.state.leave();
        settle(&mut rt);
        press(&mut rt, "topic");
        rt.ime(rune::Ime::Commit("Diário".into()));
        press(&mut rt, "use-material");
        rt.ime(rune::Ime::Commit("Texto particular.".into()));
        settle(&mut rt);
        assert_eq!(rt.state.material.text, "Texto particular.");
        rt.state.leave_demo();
        wait(&mut rt);
        assert!(!rt.state.is_demo());
        assert_eq!(rt.state.topic.text, "");
        assert_eq!(rt.state.material.text, "");
        assert!(!rt.state.material_open);
        rt.state.close().expect("the worker runs").join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn every_stored_material_can_be_deleted_but_not_during_a_wait() {
        let mut rt = topic_page();
        let home = |engine| {
            Reply::Home(Home {
                engine,
                topics: Vec::new(),
                // More than the recent topics on the list.
                materials: ["A", "B", "C", "D"].map(String::from).into(),
                reviews: 1,
            })
        };
        rt.state.receive(home(Engine::Missing));
        settle(&mut rt);
        assert!(rt.find("next").is_some());
        assert!(rt.find("forget-3").is_some(), "without Antigravity too");
        rt.state.receive(home(Engine::Ready));
        settle(&mut rt);
        let off = |rt: &Runtime<State>| {
            rt.elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some("forget-3"))
                .expect("on screen")
                .disabled
        };
        assert!(!off(&rt));
        let (x, y) = rt.find("review").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(rt.state.busy());
        assert!(off(&rt));
    }

    #[test]
    fn a_stored_material_is_shown_and_can_be_deleted() {
        let (mut rt, dir, _) = live("lesson");
        press(&mut rt, "topic");
        rt.ime(rune::Ime::Commit("Juros".into()));
        press(&mut rt, "use-material");
        rt.ime(rune::Ime::Commit("Juros sobre juros.".into()));
        settle(&mut rt);
        press(&mut rt, "start");
        wait(&mut rt);
        rt.state.leave();
        wait(&mut rt);
        assert!(rt.find("forget-0").is_some());
        assert!(rt.find("forget-typed").is_none());
        press(&mut rt, "topic");
        rt.ime(rune::Ime::Commit("Juros".into()));
        settle(&mut rt);
        assert!(rt.find("forget-typed").is_some());
        press(&mut rt, "forget-typed");
        wait(&mut rt);
        assert!(rt.find("forget-typed").is_none());
        assert!(rt.find("forget-0").is_none());
        assert!(rt.find("topic-0").is_some());
        assert_eq!(focused(&rt).as_deref(), Some("topic"));
        let store = Store::open(dir.join("fio.db")).unwrap();
        assert_eq!(store.material("Juros").unwrap(), None);
        rt.state.close().expect("the worker runs").join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_text_file_fills_the_field() {
        let dir = std::env::temp_dir().join(format!("fio-file-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("notas.md");
        std::fs::write(&path, b"a\xe7\xe3o\r\nfim").unwrap();
        let mut rt = topic_page();
        press(&mut rt, "use-material");
        press(&mut rt, "open-file");
        let (_, options) = rt.file_dialog().expect("the system window is asked for");
        assert_eq!(options.filters[0].1, ["txt", "md"]);
        rt.state.load_material(path);
        read(&mut rt);
        assert_eq!(rt.state.material.text, "ação\nfim");
        assert_eq!(rt.state.material_note, None);
        rt.state.load_material(dir.join("sumiu.txt"));
        read(&mut rt);
        assert_eq!(rt.state.material.text, "ação\nfim");
        assert!(rt.state.material_note.is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_lesson_starts_with_the_material() {
        let (mut rt, dir, _) = live("lesson");
        press(&mut rt, "topic");
        rt.ime(rune::Ime::Commit("Juros".into()));
        settle(&mut rt);
        press(&mut rt, "use-material");
        rt.ime(rune::Ime::Commit("Juros sobre juros.".into()));
        settle(&mut rt);
        press(&mut rt, "start");
        wait(&mut rt);
        assert_eq!(kind(&rt), Some(Kind::Explain));
        let prompts = std::fs::read_to_string(dir.join("agent/prompts.log")).unwrap();
        assert!(
            prompts.contains(r#""text":"Juros sobre juros.""#),
            "{prompts}"
        );
        rt.state.close().expect("the worker runs").join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn going_back_after_a_lesson_that_did_not_start_keeps_the_pasted_text() {
        let mut rt = topic_page();
        press(&mut rt, "topic");
        rt.ime(rune::Ime::Commit("Juros".into()));
        press(&mut rt, "use-material");
        rt.ime(rune::Ime::Commit("Texto que demorei a juntar.".into()));
        settle(&mut rt);
        rt.state.receive(Reply::Trouble(Trouble {
            title: "Sem resposta".into(),
            body: "Tente de novo.".into(),
        }));
        settle(&mut rt);
        press(&mut rt, "leave");
        assert!(rt.state.trouble.is_none());
        assert_eq!(rt.state.topic.text, "Juros");
        assert_eq!(rt.state.material.text, "Texto que demorei a juntar.");
        assert!(rt.state.material_open);
    }

    #[test]
    fn a_file_that_cannot_be_read_as_text_says_what_to_do_instead() {
        let dir = std::env::temp_dir().join(format!("fio-utf16-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // What Windows programs call "Unicode".
        let path = dir.join("unicode.txt");
        std::fs::write(&path, b"\xff\xfeo\x00i\x00").unwrap();
        let mut rt = topic_page();
        press(&mut rt, "use-material");
        rt.state.load_material(path);
        read(&mut rt);
        let note = rt.state.material_note.expect("a note");
        assert!(note.contains("cole"), "{note}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_note_about_a_file_keeps_the_focus_on_its_button() {
        let mut rt = topic_page();
        press(&mut rt, "use-material");
        tab(&mut rt);
        assert_eq!(focused(&rt).as_deref(), Some("open-file"));
        rt.state
            .load_material(std::env::temp_dir().join("fio-no-such-file.txt"));
        read(&mut rt);
        assert!(rt.state.material_note.is_some());
        assert_eq!(focused(&rt).as_deref(), Some("open-file"));
    }
}
