//! Runs the tutor on its own thread, so the window never waits for it.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread::{self, JoinHandle};

use rune::Waker;
use tutor_core::lesson::{Ask, Reply, Trouble};
use tutor_core::store::Store;
use tutor_core::tutor::{Agent, Antigravity, Brake, Tutor, system_clock};

pub struct Worker {
    asks: Sender<Message>,
    replies: Receiver<(u64, Reply)>,
    brake: Brake,
    /// The last request sent. Replies to older ones are dropped.
    last: u64,
    thread: Option<JoinHandle<()>>,
}

struct Message {
    number: u64,
    ask: Ask,
    /// This request took the place of one that was interrupted.
    releases: bool,
}

impl Worker {
    pub fn spawn(waker: Waker) -> Self {
        Self::with(waker, open)
    }

    /// `open` runs on the worker thread, again on each request until it succeeds.
    pub fn with<A: Agent + 'static>(
        waker: Waker,
        open: impl Fn() -> Option<Tutor<A>> + Send + 'static,
    ) -> Self {
        let (asks, inbox) = channel::<Message>();
        let (outbox, replies) = channel();
        let brake = Brake::default();
        let held = brake.clone();
        let thread = thread::spawn(move || {
            let mut tutor = None;
            while let Ok(message) = inbox.recv() {
                // Requests still in line when the app closes are not served.
                if held.is_shut() {
                    break;
                }
                if message.releases {
                    held.release();
                }
                if tutor.is_none() {
                    tutor = open().map(|tutor| tutor.with_brake(held.clone()));
                }
                let reply = tutor
                    .as_mut()
                    .map_or_else(no_storage, |tutor| tutor.handle(message.ask));
                if outbox.send((message.number, reply)).is_err() {
                    break;
                }
                waker();
            }
        });
        Self {
            asks,
            replies,
            brake,
            last: 0,
            thread: Some(thread),
        }
    }

    pub fn send(&mut self, ask: Ask) {
        self.post(ask, false);
    }

    /// Ends the request on its way and serves this one in its place.
    pub fn send_instead(&mut self, ask: Ask) {
        self.brake.pull();
        self.post(ask, true);
    }

    fn post(&mut self, ask: Ask, releases: bool) {
        self.last += 1;
        // If the thread is gone, `receive` reports it.
        let _ = self.asks.send(Message {
            number: self.last,
            ask,
            releases,
        });
    }

    pub fn receive(&self) -> Option<Reply> {
        loop {
            match self.replies.try_recv() {
                Ok((number, reply)) if number == self.last => return Some(reply),
                Ok(_) => {}
                Err(TryRecvError::Empty) => return None,
                Err(TryRecvError::Disconnected) => {
                    return Some(trouble(
                        "O Fio tropeçou",
                        "Feche e abra de novo. Seu lugar está guardado.",
                    ));
                }
            }
        }
    }

    /// Ends the agent. The app may go away once the returned thread is done.
    pub fn close(&mut self) -> Option<JoinHandle<()>> {
        self.brake.shut();
        // Hanging up lets the thread leave its loop.
        self.asks = channel().0;
        self.thread.take()
    }
}

impl Drop for Worker {
    /// The thread ends by itself; the window does not wait for it here.
    fn drop(&mut self) {
        self.brake.shut();
    }
}

fn open() -> Option<Tutor<Antigravity>> {
    let folder = data_folder()?;
    std::fs::create_dir_all(&folder).ok()?;
    let store = Store::open(folder.join("fio.db")).ok()?;
    let agent = Antigravity {
        cwd: folder.join("vazio"),
    };
    Some(Tutor::new(agent, store, system_clock))
}

fn data_folder() -> Option<PathBuf> {
    let from = |name: &str| std::env::var_os(name).map(PathBuf::from);
    if cfg!(windows) {
        Some(from("LOCALAPPDATA")?.join("Fio"))
    } else {
        from("XDG_DATA_HOME")
            .filter(|path| path.is_absolute())
            .or_else(|| Some(from("HOME")?.join(".local/share")))
            .map(|path| path.join("fio"))
    }
}

fn no_storage() -> Reply {
    trouble(
        "Não consegui abrir a pasta do Fio",
        "Veja se há espaço no disco e tente de novo.",
    )
}

fn trouble(title: &str, body: &str) -> Reply {
    Reply::Trouble(Trouble {
        title: title.into(),
        body: body.into(),
    })
}
