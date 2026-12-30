//! The screens. One sheet of glass stays put and reshapes; its contents change.

use std::cmp::Ordering;

use rune::tok::motion;
use rune::{
    Color, Cx, El, FileDialogOptions, ScrollSpec, Transition, Tx, col, el, row, text, text_input,
};

use crate::look::{
    BODY, LABEL, Look, SMALL, TITLE, area, field, ink, ink_faint, ink_soft, option, primary, quiet,
    thread,
};
use crate::sky;
use crate::state::State;
use crate::visual::visual;
use tutor_core::lesson::{Ask, Engine, Kind, Step, Trouble};

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    cx.web_focus();
    cx.focus_ring(2.0, 3.0, thread());
    let look = Look::new(cx);
    s.backdrop.reduced.set(cx.system_reduced_motion());

    // The sky of a topic, alone or closing a session, lies open on the backdrop.
    let sky = match (&s.trouble, &s.step, &s.sky) {
        (None, Some(step), _) => step.sky.as_ref().map(|sky| (sky, true)),
        (None, None, sky) => sky.as_ref().map(|sky| (sky, false)),
        _ => None,
    };
    let open = sky.is_some();
    let page = match (&s.trouble, &s.step, s.engine) {
        (Some(trouble), ..) => stumble(s, trouble),
        _ if let Some((sky, end)) = sky => sky::page(s, sky, end, look, cx.window_width()),
        (_, Some(step), _) => lesson(s, step, look),
        (_, _, Engine::Ready) => start(s, look),
        (_, _, Engine::Checking) => opening(s),
        (_, _, engine) => connect(s, engine),
    };
    // Pages cross over with a short lift while the glass around them reshapes.
    let page = page
        .key(format!("page-{}", s.page))
        .w_full()
        .transition(Transition::asymmetric(
            Transition::opacity().combined(Transition::offset(0.0, 14.0)),
            Transition::opacity().combined(Transition::blur(3.0)),
        ));
    let beside = !open
        && look.wide
        && s.trouble.is_none()
        && s.step.as_ref().is_some_and(|step| step.visual.is_some());
    let sheet = if open {
        col()
            .key("open-sky")
            .w_full()
            .items_center()
            .shrink_by(0.0)
            .child(page.items_center())
    } else {
        look.glass(col(), 30.0)
            .key("sheet")
            .w_full()
            .max_w(if beside { 960.0 } else { 600.0 })
            .shrink_by(0.0)
            .padding(if look.narrow { 24.0 } else { 38.0 })
            .motion(motion::CALM)
            .child(page)
    };

    let mut middle = col()
        .key("middle")
        .w_full()
        .items_center()
        .shrink_by(0.0)
        .gap(16.0)
        .child(sheet);
    if let Some(step) = &s.step
        && step.kind != Kind::End
        && s.trouble.is_none()
    {
        middle = middle.child(help(look, step.review, step.challenge));
    }

    col()
        .key("root")
        .w_full()
        .h_full()
        .on_window_focus(|s: &mut State, focused, _: &mut Tx| s.backdrop.focused = focused)
        .on_pointer_move_local(|s: &mut State, at, tx: &mut Tx| {
            s.backdrop.follow(at.window_x, at.window_y);
            tx.live_only();
        })
        .child(s.backdrop.layer())
        .child(top(s))
        .child(
            col()
                .key("scroll")
                .w_full()
                .grow(1.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(
                    col()
                        .w_full()
                        .min_h((cx.window_height() - 88.0).max(0.0))
                        .center()
                        .px(match (open, look.narrow) {
                            (true, _) if cx.window_width() >= sky::WIDE_MIN => 0.0,
                            (_, true) => 14.0,
                            _ => 28.0,
                        })
                        .py(match (open, look.short) {
                            (true, _) => 0.0,
                            (false, true) => 8.0,
                            (false, false) => 20.0,
                        })
                        .child(middle),
                ),
        )
}

/// A press that may change the page.
pub fn press(act: impl Fn(&mut State) + 'static) -> impl Fn(&mut State, &mut Tx) {
    move |s: &mut State, tx: &mut Tx| {
        s.pressed(tx.by_keys());
        act(s);
    }
}

/// A press whose control goes away or is disabled while the answer is on its way.
pub fn press_and_wait(act: impl Fn(&mut State) + 'static) -> impl Fn(&mut State, &mut Tx) {
    move |s: &mut State, tx: &mut Tx| {
        s.pressed(tx.by_keys());
        act(s);
        s.waits(tx);
    }
}

/// Cancelling a wait.
pub fn press_give_up(s: &mut State, tx: &mut Tx) {
    s.pressed(tx.by_keys());
    s.give_up();
    s.refocus_later();
}

fn top(s: &State) -> El {
    let paused = s.backdrop.paused;
    let bar = row()
        .w_full()
        .h(64.0)
        .shrink_by(0.0)
        .px(26.0)
        .center_y()
        .child(
            text("Fio")
                .font(rune::TextStyle::new(20.0, 650.0).lh(26.0))
                .color(ink()),
        );
    let bar = if s.is_demo() {
        bar.child(
            text("Aula de exemplo, sem IA")
                .font(SMALL)
                .color(ink())
                .pl(12.0),
        )
    } else {
        bar
    };
    let bar = bar.child(el().grow(1.0));
    let bar = if s.sky.is_some() && s.step.is_none() && s.trouble.is_none() {
        bar.child(
            quiet("Início")
                .key("home")
                .color(ink())
                .tab_index(0)
                .on_press(press(State::leave)),
        )
    } else {
        bar
    };
    let bar = if s.can_go_live() {
        bar.child(
            quiet("Sair do exemplo")
                .key("leave-demo")
                .color(ink())
                .tab_index(0)
                .on_press(press(State::leave_demo)),
        )
    } else {
        bar
    };
    bar.child(
        quiet(if paused {
            "Animar o fundo"
        } else {
            "Pausar o fundo"
        })
        .key("pause-backdrop")
        .color(ink())
        .tab_index(0)
        .on_press(|s: &mut State| s.backdrop.paused = !s.backdrop.paused),
    )
}

/// Keeps an amount on one line: "R$ 110" never breaks after the sign.
fn unbroken(words: &str) -> String {
    words.replace("R$ ", "R$\u{a0}")
}

fn title(words: &str) -> El {
    text(unbroken(words))
        .key("title")
        .font(TITLE)
        .color(ink())
        .w_full()
        .wrap()
        .role("heading")
        // Focus can rest here, where Enter does nothing; Tab goes on from it.
        .focusable(true)
        .tab_index(-1)
}

fn paragraph(words: &str) -> El {
    text(unbroken(words))
        .font(BODY)
        .color(ink_soft())
        .w_full()
        .wrap()
}

/// The moment between opening and knowing whether the learner is signed in.
fn opening(s: &State) -> El {
    let page = col()
        .gap(14.0)
        .child(title("Só um instante"))
        .child(paragraph("Estou chamando o Antigravity."));
    if !s.slow {
        return page;
    }
    page.child(
        paragraph(
            "Está demorando mais que o normal. Enquanto isso, você pode ver uma aula de exemplo.",
        )
        .role("status"),
    )
    .child(row().child(try_demo()))
}

fn try_demo() -> El {
    quiet("Ver uma aula de exemplo")
        .key("try-demo")
        .on_press(press(State::try_demo))
}

fn cancel() -> El {
    quiet("Cancelar").key("give-up").on_press(press_give_up)
}

/// Trouble says what happened and keeps the way forward one press away.
fn stumble(s: &State, trouble: &Trouble) -> El {
    col()
        .gap(14.0)
        .child(title(&trouble.title))
        .child(paragraph(&trouble.body))
        .child(
            row()
                .pt(10.0)
                .gap(8.0)
                .center_y()
                .child(
                    primary(
                        if s.busy() {
                            "Tentando…"
                        } else {
                            "Tentar de novo"
                        },
                        !s.busy(),
                    )
                    .key("retry")
                    .on_press(press_and_wait(State::retry)),
                )
                .child(if s.waiting_for_sign_in() {
                    cancel()
                } else {
                    quiet("Voltar ao início")
                        .key("leave")
                        .on_press(press(State::leave))
                }),
        )
}

fn connect(s: &State, engine: Engine) -> El {
    let missing = engine == Engine::Missing;
    let (head, body, action, ask) = if missing {
        (
            "Aprenda uma coisa de cada vez",
            "O Fio conversa com você usando o Antigravity, um programa do Google. O primeiro passo é instalar esse programa.",
            "Instalar o Antigravity",
            Ask::Install,
        )
    } else {
        (
            "Agora entre com sua conta Google",
            "O navegador vai abrir na página do Google. Entre na conta que tem o seu plano e volte para cá. O Fio não vê a sua senha.",
            "Entrar com Google",
            Ask::SignIn,
        )
    };
    let label = match (s.busy(), missing) {
        (true, true) => "Instalando…",
        (true, false) => "Esperando você entrar…",
        _ => action,
    };
    let aside = if s.waiting_for_sign_in() {
        Some(cancel())
    } else if s.busy() || s.is_demo() {
        None
    } else if s.reviews > 0 {
        Some(review(s.reviews))
    } else {
        Some(try_demo())
    };
    col()
        .gap(14.0)
        .child(progress(
            &["Preparar", "Entrar", "Aprender"].map(String::from),
            usize::from(!missing),
            None,
        ))
        .child(title(head))
        .child(paragraph(body))
        .child(
            row()
                .pt(10.0)
                .gap(8.0)
                .center_y()
                .child(
                    primary(label, !s.busy())
                        .key("next")
                        .on_press(press_and_wait(move |s| s.ask(ask.clone()))),
                )
                .children(aside),
        )
        .child(
            text("Para maiores de 18 anos. O que você escreve nas aulas vai para o Google e conta no plano da sua conta. Seu progresso fica neste computador.")
                .font(SMALL)
                .color(ink_faint())
                .w_full()
                .wrap(),
        )
        .children(stored_materials(s))
}

fn start(s: &State, look: Look) -> El {
    let ready = !s.topic.text.trim().is_empty() && !s.busy() && !s.reading_file();
    let input = field(
        text_input(&s.topic, BODY).placeholder("Escreva do seu jeito", ink_faint()),
        s.topic.focused,
    )
    .key("topic")
    .label("O que você quer aprender?")
    .on_edit(|s: &mut State| &mut s.topic)
    .on_submit(|s: &mut State, _: &mut Tx| {
        s.pressed(true);
        s.start();
    });

    let times = [5_u8, 15, 25].map(|minutes| {
        let on = s.minutes == minutes;
        quiet(&format!("{minutes} min"))
            .key(format!("time-{minutes}"))
            .role("radio")
            .checked(on)
            .color(if on { ink() } else { ink_soft() })
            .fill(Color::WHITE.alpha(if on { 0.18 } else { 0.0 }))
            .on_press(press(move |s| s.minutes = minutes))
    });
    let time = row()
        .gap(4.0)
        .center_y()
        .child(text("Tenho").font(SMALL).color(ink_faint()).pr(4.0))
        .children(times);
    let go = primary(
        if s.busy() {
            "Preparando…"
        } else {
            "Começar"
        },
        ready,
    )
    .key("start")
    .on_press(press_and_wait(State::start));
    let go = row()
        .gap(8.0)
        .center_y()
        .children(
            s.waiting_for_lesson()
                .then(|| quiet("Cancelar").key("give-up").on_press(press_give_up)),
        )
        .child(go);
    let controls = if look.narrow {
        col().w_full().gap(14.0).child(time).child(go)
    } else {
        row()
            .w_full()
            .center_y()
            .child(time)
            .child(el().grow(1.0))
            .child(go)
    };

    let mut page = col()
        .gap(18.0)
        .child(title("O que você quer aprender?"))
        .child(input)
        .child(own_material(s))
        .child(controls);
    if !s.topics.is_empty() {
        page = page.child(
            col()
                .w_full()
                .gap(8.0)
                .pt(12.0)
                .child(
                    text("Continuar de onde parou")
                        .font(SMALL)
                        .color(ink_faint()),
                )
                .children(s.topics.iter().enumerate().map(|(i, topic)| {
                    option()
                        .key(format!("topic-{i}"))
                        .label(format!("{}. {}", topic.name, topic.resume))
                        .child(text(&*topic.name).font(LABEL).color(ink()))
                        .child(
                            text(&*topic.resume)
                                .font(SMALL)
                                .color(ink_soft())
                                .w_full()
                                .wrap(),
                        )
                        .on_press(press({
                            let name = topic.name.clone();
                            move |s| {
                                let (topic, minutes) = (name.clone(), s.minutes);
                                s.ask(Ask::Open { topic, minutes });
                            }
                        }))
                })),
        );
    }
    if s.reviews > 0 {
        page = page.child(row().child(review(s.reviews)));
    }
    page.children(stored_materials(s))
}

/// Every stored text, so none is kept without the learner seeing it.
fn stored_materials(s: &State) -> Option<El> {
    (!s.materials.is_empty()).then(|| {
        col()
            .w_full()
            .gap(4.0)
            .pt(12.0)
            .child(
                text("Materiais seus guardados neste computador")
                    .font(SMALL)
                    .color(ink_faint())
                    .w_full()
                    .wrap(),
            )
            .children(s.materials.iter().enumerate().map(|(i, topic)| {
                let label = format!("Apagar o de {topic}");
                row().child(forget_material(s, topic, &label, format!("forget-{i}")))
            }))
    })
}

/// Deletes the stored text of a topic. Off during a wait, which would drop the
/// request.
fn forget_material(s: &State, topic: &str, label: &str, key: String) -> El {
    let name = topic.to_owned();
    let button = quiet(label);
    let button = if s.busy() {
        button.color(ink_faint()).disabled(true)
    } else {
        button
    };
    button
        .key(key)
        .label(format!("Apagar o material guardado de {topic}"))
        .on_press(press_and_wait(move |s| {
            s.ask(Ask::ForgetMaterial(name.clone()));
        }))
}

/// Studying from the learner's own text: one quiet line until it is wanted.
fn own_material(s: &State) -> El {
    let stored = s.uses_stored_material().then(|| {
        col()
            .w_full()
            .gap(4.0)
            .child(
                text("Você já tem um material guardado neste assunto, e a aula vai usar ele.")
                    .role("status")
                    .font(SMALL)
                    .color(ink())
                    .w_full()
                    .wrap(),
            )
            .child(row().child(forget_material(
                s,
                s.topic.text.trim(),
                "Apagar o material guardado",
                "forget-typed".into(),
            )))
    });
    col()
        .w_full()
        .gap(8.0)
        .children(stored)
        .child(material_field(s))
}

fn material_field(s: &State) -> El {
    if !s.material_open {
        return row().child(quiet("Usar meu material").key("use-material").on_press(
            |s: &mut State, tx: &mut Tx| {
                s.pressed(tx.by_keys());
                s.material_open = true;
                tx.focus("material", tx.by_keys());
            },
        ));
    }
    let input = text_input(&s.material, BODY)
        .placeholder("Cole aqui o texto que você quer estudar", ink_faint())
        .key("material")
        .label("Seu material")
        .return_inserts_newline(true)
        .on_edit(|s: &mut State| &mut s.material)
        .on_input_change(|s: &mut State, _: &mut Tx| s.edited_material())
        .on_submit(|s: &mut State, _: &mut Tx| {
            s.pressed(true);
            s.start();
        });
    let mut block = col()
        .w_full()
        .gap(8.0)
        .child(area(input, s.material.focused));
    let notes = [
        s.material_cut(),
        s.material_note,
        s.reading_file().then_some("Abrindo o arquivo…"),
    ];
    for note in notes.into_iter().flatten() {
        // Keyed, like what follows: a note that appears must not move focus.
        block = block.child(
            text(note.to_owned())
                .key(format!("note-{note}"))
                .role("status")
                .font(SMALL)
                .color(ink())
                .w_full()
                .wrap(),
        );
    }
    block
        .child(
            text(if s.is_demo() {
                "A aula de exemplo não usa o seu material: ele não é enviado nem guardado."
            } else {
                "O texto vai para o Google junto com a aula, pelo Antigravity, usa a cota da sua conta e fica guardado neste computador para as próximas aulas deste assunto, até você apagar aqui."
            })
                .key("material-privacy")
                .font(SMALL)
                .color(ink_faint())
                .w_full()
                .wrap(),
        )
        .child(
            row()
                .key("material-actions")
                .gap(8.0)
                .child(quiet("Abrir arquivo").key("open-file").on_press(open_file))
                .child(quiet("Tirar material").key("drop-material").on_press(
                    |s: &mut State, tx: &mut Tx| {
                        s.pressed(tx.by_keys());
                        s.drop_material();
                        tx.focus("use-material", tx.by_keys());
                    },
                )),
        )
}

/// The system's own window for picking a text file.
fn open_file(s: &mut State, tx: &mut Tx) {
    s.pressed(tx.by_keys());
    let options = FileDialogOptions {
        title: "Abrir um texto".into(),
        ..FileDialogOptions::default()
    }
    .filter("Texto", &["txt", "md"]);
    tx.open_file(options, |s: &mut State, result, _| match result {
        Ok(Some(path)) => s.load_material(path),
        Ok(None) => {}
        Err(_) => s.material_note = Some("Não consegui abrir a janela de arquivos."),
    });
}

/// Reviews need no AI, so this also shows up when there is no connection.
fn review(count: usize) -> El {
    let label = if count == 1 {
        "Relembrar com 1 pergunta".to_owned()
    } else {
        format!("Relembrar com {count} perguntas")
    };
    quiet(&label)
        .key("review")
        .on_press(press_and_wait(|s| s.ask(Ask::Review)))
}

fn lesson(s: &State, step: &Step, look: Look) -> El {
    let progress = progress(
        &step.path,
        step.at,
        s.busy().then_some("Pensando no próximo passo…"),
    );
    let words = col()
        .gap(14.0)
        .child(title(&step.title))
        .children(step.body.iter().map(|words| paragraph(words)));
    let action = match step.kind {
        Kind::Question if !step.choices.is_empty() => {
            col()
                .w_full()
                .gap(8.0)
                .children(step.choices.iter().enumerate().map(|(i, choice)| {
                    let answer = choice.clone();
                    option()
                        .key(format!("choice-{i}"))
                        .label(choice.clone())
                        .child(
                            row()
                                .center_y()
                                .gap(12.0)
                                .child(
                                    el().size(10.0, 10.0)
                                        .shrink_by(0.0)
                                        .radius(5.0)
                                        .border(1.5, thread().alpha(0.9)),
                                )
                                .child(text(unbroken(choice)).font(LABEL).color(ink()).wrap()),
                        )
                        .on_press(press(move |s| s.ask(Ask::Answer(answer.clone()))))
                }))
        }
        Kind::Question => {
            let ready = !s.answer.text.trim().is_empty() && !s.busy();
            let input = field(
                text_input(&s.answer, BODY).placeholder("Sua resposta", ink_faint()),
                s.answer.focused,
            )
            .key("answer")
            .label("Sua resposta")
            .on_edit(|s: &mut State| &mut s.answer)
            .on_submit(|s: &mut State, _: &mut Tx| {
                s.pressed(true);
                s.send_answer();
            });
            col().w_full().gap(14.0).child(input).child(
                row().child(
                    primary("Responder", ready)
                        .key("send")
                        .on_press(press_and_wait(State::send_answer)),
                ),
            )
        }
        Kind::End => row().child(
            primary("Voltar ao início", true)
                .key("leave")
                .on_press(press(State::leave)),
        ),
        Kind::Explain | Kind::Feedback => row().child(
            primary("Continuar", !s.busy())
                .key("continue")
                .on_press(press_and_wait(|s| s.ask(Ask::Continue))),
        ),
    };
    let action = action.pt(if look.short { 4.0 } else { 10.0 });
    let page = col().gap(14.0).child(progress);
    let Some(shown) = &step.visual else {
        return page.child(words.w_full().child(action));
    };
    let shown = visual(shown, &s.values, s.picked, look.narrow, !look.wide);
    if look.wide {
        // Side by side, so the way on never leaves the screen.
        page.child(
            row()
                .w_full()
                .gap(30.0)
                .child(words.w(0.0).grow(1.0).child(action))
                .child(col().w(0.0).grow(1.15).child(shown)),
        )
    } else {
        page.child(words.w_full()).child(shown).child(action)
    }
}

/// Ways to bend the lesson, always in the same place.
fn help(look: Look, review: bool, challenge: bool) -> El {
    let item = |label: &str, key: &'static str, ask: Ask| {
        quiet(label)
            .key(key)
            .tab_index(3)
            .on_press(press(move |s| s.ask(ask.clone())))
    };
    let first = [
        item("Travei", "stuck", Ask::Stuck),
        item("Já sei isso", "known", Ask::Known),
    ];
    let second = [
        item("Quero ir mais fundo", "deeper", Ask::Deeper),
        quiet("Parar por hoje")
            .key("stop")
            .tab_index(3)
            .on_press(press(State::stop)),
    ];
    let bar = if review {
        let [_, stop] = second;
        row().child(stop)
    } else if challenge {
        // A challenge gives no clues, so it offers none.
        row().gap(2.0).children(second)
    } else if look.narrow {
        col()
            .items_center()
            .child(row().children(first))
            .child(row().children(second))
    } else {
        row().gap(2.0).children(first).children(second)
    };
    look.glass(bar, 24.0)
        .key("help")
        .padding(6.0)
        .shrink_by(0.0)
        .transition(Transition::opacity())
}

/// The thread: a lit strand up to where you are, a knot at each part of the way.
/// Only the current part is named, so any number of parts and any name fits.
/// While waiting, `status` takes the place of the name, so nothing moves.
fn progress(names: &[String], at: usize, status: Option<&str>) -> El {
    let mut line = row().w_full().center_y().h(12.0);
    for i in 0..names.len() {
        if i > 0 {
            line = line.child(el().h(2.0).grow(1.0).mx(8.0).radius(1.0).fill(if i <= at {
                thread().alpha(0.9)
            } else {
                Color::WHITE.alpha(0.18)
            }));
        }
        let (size, fill) = match i.cmp(&at) {
            Ordering::Equal => (10.0, thread()),
            Ordering::Less => (8.0, thread().alpha(0.9)),
            Ordering::Greater => (8.0, Color::WHITE.alpha(0.42)),
        };
        line = line.child(
            el().size(size, size)
                .shrink_by(0.0)
                .radius(size / 2.0)
                .fill(fill),
        );
    }
    let name = names.get(at).map_or("", |n| n);
    let caption = status.map_or_else(
        || format!("{name}, parte {} de {}", at + 1, names.len()),
        String::from,
    );
    col().w_full().gap(8.0).pb(8.0).child(line).child(
        text(caption)
            .role("status")
            .font(SMALL)
            .color(ink_faint())
            .w_full()
            .wrap(),
    )
}
