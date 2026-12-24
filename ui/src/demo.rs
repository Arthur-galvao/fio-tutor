//! A scripted lesson. It never calls an AI, so anyone can look around, and the
//! screens can be tested, without an account or any quota.

use tutor_core::lesson::{Ask, Engine, Home, Kind, Reply, Step, Topic};

pub struct Demo {
    question_next: bool,
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            question_next: true,
        }
    }
}

fn home(engine: Engine) -> Reply {
    Reply::Home(Home {
        engine,
        topics: Demo::topics(),
        reviews: 4,
    })
}

fn step(kind: Kind, at: usize, title: &str, body: &[&str], choices: &[&str]) -> Reply {
    let own = |items: &[&str]| items.iter().map(|s| (*s).to_owned()).collect();
    Reply::Step(Step {
        kind,
        title: title.into(),
        body: own(body),
        choices: own(choices),
        path: own(&["O que é juro", "Juro sobre juro", "Quanto tempo leva"]),
        at,
        review: false,
    })
}

impl Demo {
    pub fn topics() -> Vec<Topic> {
        [
            (
                "Juros compostos",
                "Quanto tempo leva para o dinheiro dobrar",
            ),
            ("Violão", "Trocar de Sol para Dó sem parar o ritmo"),
        ]
        .map(|(name, resume)| Topic {
            name: name.into(),
            resume: resume.into(),
        })
        .into()
    }

    pub fn reply(&mut self, ask: Ask) -> Reply {
        let question_next = std::mem::replace(&mut self.question_next, false);
        match ask {
            Ask::Home => home(Engine::Ready),
            Ask::Install => home(Engine::SignedOut),
            Ask::SignIn => home(Engine::Ready),
            Ask::Start { .. } | Ask::Resume(_) => {
                self.question_next = true;
                step(
                    Kind::Explain,
                    1,
                    "O juro também rende",
                    &[
                        "Você guarda R$ 100 e ganha 10% no primeiro mês. Agora tem R$ 110.",
                        "No segundo mês, os 10% são calculados sobre os R$ 110, e não sobre os R$ 100 do começo.",
                    ],
                    &[],
                )
            }
            Ask::Continue if !question_next => Self::end(),
            Ask::Continue | Ask::Review => step(
                Kind::Question,
                1,
                "Quanto você tem no fim do segundo mês?",
                &["Um palpite já ajuda. Errar aqui não conta contra você."],
                &["R$ 120", "R$ 121", "R$ 210"],
            ),
            Ask::Answer(text)
                if ["121", "242"].iter().any(|n| text.contains(n)) || text.trim() == "11" =>
            {
                step(
                    Kind::Feedback,
                    1,
                    "Isso mesmo",
                    &[
                        "Os 10% são sempre sobre o valor que já cresceu. R$ 110 rendem R$ 11 e viram R$ 121.",
                        "Aquele R$ 1 a mais é o juro que veio do próprio juro.",
                    ],
                    &[],
                )
            }
            Ask::Answer(_) => step(
                Kind::Feedback,
                1,
                "Quase: o segundo mês parte de R$ 110",
                &[
                    "Os 10% agora são sobre R$ 110, então rendem R$ 11.",
                    "R$ 110 mais R$ 11 dá R$ 121.",
                ],
                &[],
            ),
            Ask::Stuck => step(
                Kind::Question,
                1,
                "Só um pedaço da conta: quanto é 10% de 110?",
                &["Para achar 10%, ande uma casa com a vírgula: 110 vira 11."],
                &[],
            ),
            Ask::Known => step(
                Kind::Question,
                1,
                "Então vamos conferir e pular",
                &["R$ 200 a 10% ao mês, juros compostos. Quanto dá depois de dois meses?"],
                &[],
            ),
            Ask::Deeper => step(
                Kind::Question,
                2,
                "Sem fazer a conta: o que pesa mais, a taxa ou o tempo?",
                &[
                    "Compare dobrar a taxa com dobrar o número de meses. Diga o que você acha e por quê.",
                ],
                &[],
            ),
            Ask::Stop => Self::end(),
        }
    }

    fn end() -> Reply {
        step(
            Kind::End,
            1,
            "Pode parar aqui",
            &[
                "Você viu por que R$ 100 viram R$ 121, e não R$ 120.",
                "Quando voltar, começamos por: quanto tempo leva para o dinheiro dobrar.",
            ],
            &[],
        )
    }
}
