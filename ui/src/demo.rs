//! A scripted lesson. It never calls an AI, so anyone can look around, and the
//! screens can be tested, without an account or any quota.

use serde_json::{Value, json};
use tutor_core::lesson::{Ask, Engine, Home, Kind, Reply, Step, Topic};
use tutor_core::sky::{Mission, Sky, Star};
use tutor_core::visual::{self, Visual};

/// Which example lesson is running.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Lesson {
    #[default]
    Interest,
    Guitar,
}

/// The questions a lesson can put to the learner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Question {
    Quiz,
    Review,
    Stuck,
    Known,
    Deeper,
}

pub struct Demo {
    lesson: Lesson,
    /// The question waiting for an answer.
    open: Option<Question>,
    /// The last question that got feedback, for an honest end message.
    answered: Option<Question>,
    /// Whether the explanation was shown.
    explained: bool,
    /// Whether "Continue" still leads to the quiz.
    quiz_next: bool,
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            lesson: Lesson::default(),
            open: None,
            answered: None,
            explained: false,
            quiz_next: true,
        }
    }
}

const FIXED_EXAMPLE: &str =
    "Este é um exemplo fixo: com uma conta, a aula seria sobre o que você escreveu.";

fn home(engine: Engine) -> Reply {
    Reply::Home(Home {
        engine,
        topics: Demo::topics(),
        materials: Vec::new(),
        reviews: 4,
    })
}

fn owned(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

fn is_guitar(topic: &str) -> bool {
    // Dropping the combining tilde also covers an accent typed as two characters.
    topic
        .to_lowercase()
        .replace('\u{303}', "")
        .split(|c: char| !c.is_alphanumeric())
        .any(|word| word == "violão" || word == "violao")
}

/// True when the only number in the text is the expected one, with or without cents.
fn says_number(text: &str, expected: &str) -> bool {
    let mut numbers = text
        .split(|c: char| !(c.is_ascii_digit() || c == ',' || c == '.'))
        .map(|token| token.trim_matches([',', '.']))
        .filter(|token| !token.is_empty());
    let (Some(number), None) = (numbers.next(), numbers.next()) else {
        return false;
    };
    let whole = [",00", ".00", ",0"]
        .iter()
        .find_map(|cents| number.strip_suffix(cents))
        .unwrap_or(number);
    whole == expected
}

/// `None` for an open question, where no answer is right or wrong.
fn check(lesson: Lesson, question: Question, text: &str) -> Option<bool> {
    let is =
        |choice: &str| text.trim().trim_end_matches('.').to_lowercase() == choice.to_lowercase();
    Some(match (lesson, question) {
        (_, Question::Deeper) => return None,
        (Lesson::Interest, Question::Quiz | Question::Review) => says_number(text, "121"),
        (Lesson::Interest, Question::Stuck) => says_number(text, "11"),
        (Lesson::Interest, Question::Known) => says_number(text, "242"),
        (Lesson::Guitar, Question::Quiz | Question::Review) => {
            is("Manter a batida e chegar no tempo seguinte")
        }
        (Lesson::Guitar, Question::Stuck) => is("Não") || is("Nao"),
        (Lesson::Guitar, Question::Known) => is("A sexta, a mais grossa"),
    })
}

fn with_visual(reply: Reply, visual: Option<Visual>) -> Reply {
    match reply {
        Reply::Step(step) => Reply::Step(Step { visual, ..step }),
        other => other,
    }
}

/// The same path a visual from the AI takes.
fn checked(visual: &Value) -> Option<Visual> {
    let visual = visual::parse(visual);
    debug_assert!(visual.is_ok(), "{visual:?}");
    visual.ok()
}

/// Goes with the explanation, so it must not show the answer to the quiz.
fn explaining(lesson: Lesson) -> Option<Visual> {
    checked(&match lesson {
        Lesson::Interest => json!({
            "type": "plot",
            "caption": "Antes de mexer na taxa, tente prever: a distância entre as linhas aumenta ou diminui?",
            "x_label": "Meses", "y_label": "R$", "x_min": 0, "x_max": 24,
            "lines": [
                {"label": "Juro sobre juro", "y": "100*(1+r/100)^x"},
                {"label": "Juro só sobre os R$ 100", "y": "100*(1+r/100*x)"}
            ],
            "controls": [{"name": "r", "label": "Taxa por mês", "unit": "%",
                "min": 1, "max": 15, "step": 1, "start": 10}],
            "readouts": [
                {"label": "Juro sobre juro, 24 meses", "value": "100*(1+r/100)^24", "unit": "R$"},
                {"label": "Só sobre os R$ 100", "value": "100*(1+r/100*24)", "unit": "R$"}
            ]
        }),
        Lesson::Guitar => json!({
            "type": "steps",
            "caption": "A contagem é a mesma do começo ao fim. Só a mão esquerda muda.",
            "steps": [
                {"label": "Tempos 1, 2 e 3", "text": "Os dedos seguram o Sol. A mão direita bate em cada tempo."},
                {"label": "Tempo 4", "text": "Solte os dedos e bata as cordas soltas."},
                {"label": "Tempo 1 de novo", "text": "Os dedos chegam no Dó e a contagem recomeça."}
            ]
        }),
    })
}

/// Goes with the feedback, when seeing it adds something to the words.
fn answering(lesson: Lesson, question: Question) -> Option<Visual> {
    let months = |money: u32, months: u32| {
        json!({
            "type": "bars", "unit": "R$",
            "caption": "Aumente os meses e veja quando a diferença começa a pesar.",
            "bars": [
                {"label": "Juro sobre juro", "value": format!("{money}*1.1^m")},
                {"label": format!("Juro só sobre os R$ {money}"), "value": format!("{money}*(1+0.1*m)")}
            ],
            "controls": [{"name": "m", "label": "Meses", "min": 1, "max": 24, "step": 1, "start": months}],
            "readouts": [{"label": "Diferença", "value": format!("{money}*1.1^m-{money}*(1+0.1*m)"), "unit": "R$"}]
        })
    };
    checked(&match (lesson, question) {
        (Lesson::Interest, Question::Quiz) => months(100, 2),
        (Lesson::Interest, Question::Known) => months(200, 2),
        (Lesson::Interest, Question::Review) => json!({
            "type": "map",
            "caption": "É uma volta: cada mês começa com um total maior.",
            "nodes": [
                {"id": "total", "label": "Dinheiro guardado", "text": "Começa em R$ 100. Depois de um mês, já são R$ 110."},
                {"id": "juro", "label": "Juro do mês", "text": "São 10% do que está guardado agora, não do que você pôs no começo."},
                {"id": "soma", "label": "Total maior", "text": "O juro entra no total. O mês seguinte parte daqui."}
            ],
            "links": [
                {"from": "total", "to": "juro", "label": "rende"},
                {"from": "juro", "to": "soma", "label": "soma"},
                {"from": "soma", "to": "total", "label": "vira"}
            ]
        }),
        (Lesson::Interest, Question::Deeper) => json!({
            "type": "bars", "unit": "R$",
            "caption": "Mude a taxa e os meses. O tempo ganha sempre?",
            "bars": [
                {"label": "Dobrar a taxa", "value": "100*(1+2*r/100)^m"},
                {"label": "Dobrar o tempo", "value": "100*(1+r/100)^(2*m)"}
            ],
            "controls": [
                {"name": "r", "label": "Taxa por mês", "unit": "%", "min": 1, "max": 15, "step": 1, "start": 10},
                {"name": "m", "label": "Meses", "min": 1, "max": 12, "step": 1, "start": 10}
            ]
        }),
        (Lesson::Guitar, Question::Known) => chord(),
        (Lesson::Guitar, Question::Deeper) => json!({
            "type": "table",
            "caption": "Cada jeito treina uma parte diferente da troca.",
            "columns": ["", "Bem devagar", "No ritmo"],
            "rows": [
                ["Você percebe", "O caminho de cada dedo", "Se chegou a tempo"],
                ["Bom para", "Acertar o acorde", "Tocar a música inteira"],
                ["Cuidado", "Não parar a contagem", "Não repetir o erro correndo"]
            ]
        }),
        (Lesson::Interest, Question::Stuck)
        | (Lesson::Guitar, Question::Quiz | Question::Review | Question::Stuck) => return None,
    })
}

/// The open C chord as it is usually drawn: nut on top, sixth string at the left.
fn chord() -> Value {
    let line = |x1, y1, x2, y2| json!({"shape": "line", "tone": "soft", "x1": x1, "y1": y1, "x2": x2, "y2": y2});
    let word = |x, y, text: &str, tone: &str| json!({"shape": "text", "tone": tone, "x": x, "y": y, "text": text});
    let string = |i: i32| 30 + 8 * i;
    let mut marks: Vec<Value> = (0..6).map(|i| line(string(i), 12, string(i), 54)).collect();
    marks.extend((0..4).map(|i| line(30, 12 + 14 * i, 70, 12 + 14 * i)));
    marks.extend([(1, 3), (2, 2), (4, 1)].map(|(at, fret)| {
        json!({"shape": "circle", "tone": "accent", "filled": true,
            "x": string(at), "y": 5 + 14 * fret, "r": 3.2})
    }));
    marks.extend([
        word(string(0), 6, "×", "accent"),
        word(string(3), 6, "○", "soft"),
    ]);
    marks.push(word(string(5), 6, "○", "soft"));
    marks.extend((1..4).map(|fret| word(80, 5 + 14 * fret, &format!("casa {fret}"), "soft")));
    json!({
        "type": "scene",
        "caption": "O Dó aberto. O × marca a sexta corda, que fica de fora; o ○, as que soam soltas.",
        "marks": marks
    })
}

impl Demo {
    /// The example sky: seven ideas on the guitar, two of them due.
    pub fn guitar_sky() -> Sky {
        let due = ["Postura da mão", "Acorde de Mi"];
        let stars = [
            "Nomes das cordas",
            "Postura da mão",
            "Acorde de Mi",
            "Acorde de Lá",
            "Batida simples",
            "Acorde de Dó",
            "Trocar Mi e Lá",
        ]
        .map(|name| Star {
            name: name.into(),
            due: due.contains(&name),
            fresh: false,
        });
        Sky {
            topic: "Violão".into(),
            stars: stars.into(),
            next: Some("Acorde de Sol".into()),
            due: owned(&due),
            practiced: false,
        }
    }

    /// The same sky right after the example lesson, its last two ideas new.
    pub fn after_a_session() -> Sky {
        let mut sky = Self::guitar_sky();
        for star in sky.stars.iter_mut().skip(5) {
            star.fresh = true;
        }
        sky.practiced = true;
        sky
    }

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
        match ask {
            Ask::Home | Ask::ForgetMaterial(_) => home(Engine::Ready),
            Ask::Install => home(Engine::SignedOut),
            Ask::SignIn => home(Engine::Ready),
            // The example is scripted: it has no use for the learner's text.
            Ask::StartWith { topic, minutes, .. } => self.reply(Ask::Start { topic, minutes }),
            // The guitar is the topic already known here, so it opens on its sky.
            Ask::Open { topic, .. } if is_guitar(&topic) => Reply::Sky(Self::guitar_sky()),
            Ask::Start { topic, .. } | Ask::Open { topic, .. } => {
                if is_guitar(&topic) {
                    self.explain(Lesson::Guitar, false)
                } else {
                    let fixed = !topic.to_lowercase().contains("juro");
                    self.explain(Lesson::Interest, fixed)
                }
            }
            Ask::Resume(1) => self.explain(Lesson::Guitar, false),
            Ask::Resume(_) => self.explain(Lesson::Interest, false),
            Ask::Review => {
                *self = Self::default();
                self.question(Question::Review)
            }
            Ask::Mission { mission, .. } => match mission {
                Mission::NewIdea => self.explain(Lesson::Guitar, false),
                Mission::Review | Mission::Challenge => {
                    *self = Self {
                        lesson: Lesson::Guitar,
                        ..Self::default()
                    };
                    if mission == Mission::Review {
                        return self.question(Question::Review);
                    }
                    let mut reply = self.question(Question::Deeper);
                    if let Reply::Step(step) = &mut reply {
                        step.challenge = true;
                    }
                    reply
                }
            },
            Ask::Continue => self.advance(),
            Ask::Answer(text) => {
                // Right after the explanation, an answer belongs to the coming quiz.
                match self
                    .open
                    .take()
                    .or(self.quiz_next.then_some(Question::Quiz))
                {
                    Some(question) => self.feedback(question, &text),
                    None => self.end(),
                }
            }
            Ask::Stuck => self.question(Question::Stuck),
            Ask::Known => self.question(Question::Known),
            Ask::Deeper => self.question(Question::Deeper),
            Ask::Stop => self.end(),
        }
    }

    fn advance(&mut self) -> Reply {
        match self.open {
            Some(question) => self.question(question),
            None if self.quiz_next => self.question(Question::Quiz),
            None => self.end(),
        }
    }

    fn step(&self, kind: Kind, at: usize, title: &str, body: &[&str], choices: &[&str]) -> Reply {
        let path = match self.lesson {
            Lesson::Interest => ["O que é juro", "Juro sobre juro", "Quanto tempo leva"],
            Lesson::Guitar => ["Os dois acordes", "A troca", "No ritmo"],
        };
        Reply::Step(Step {
            kind,
            title: title.into(),
            body: owned(body),
            visual: None,
            choices: owned(choices),
            path: owned(&path),
            at,
            review: matches!(self.open.or(self.answered), Some(Question::Review)),
            challenge: false,
            sky: (kind == Kind::End && self.lesson == Lesson::Guitar).then(Self::after_a_session),
        })
    }

    fn explain(&mut self, lesson: Lesson, fixed_example: bool) -> Reply {
        *self = Self {
            lesson,
            explained: true,
            ..Self::default()
        };
        let (title, mut body) = match lesson {
            Lesson::Interest => (
                "O juro também rende",
                vec![
                    "Você guarda R$ 100 e ganha 10% no primeiro mês. Agora tem R$ 110.",
                    "No segundo mês, os 10% são calculados sobre os R$ 110, e não sobre os R$ 100 do começo.",
                ],
            ),
            Lesson::Guitar => (
                "A batida não espera",
                vec![
                    "A mão direita conta 1, 2, 3, 4 sem parar. A esquerda troca de Sol para Dó na virada da contagem.",
                    "No começo, vale bater as cordas soltas no último tempo enquanto os dedos mudam de lugar.",
                ],
            ),
        };
        if fixed_example {
            body.insert(0, FIXED_EXAMPLE);
        }
        let step = self.step(Kind::Explain, 1, title, &body, &[]);
        with_visual(step, explaining(lesson))
    }

    fn question(&mut self, question: Question) -> Reply {
        self.open = Some(question);
        self.quiz_next = false;
        let ask = |at, title, body: &str, choices: &[&str]| {
            self.step(Kind::Question, at, title, &[body], choices)
        };
        match (self.lesson, question) {
            (Lesson::Interest, Question::Quiz) => ask(
                1,
                "Quanto você tem no fim do segundo mês?",
                "Um palpite já ajuda. Errar aqui não conta contra você.",
                &["R$ 120", "R$ 121", "R$ 210"],
            ),
            (Lesson::Interest, Question::Review) => ask(
                1,
                "Para relembrar: quanto R$ 100 viram em dois meses?",
                "A taxa é de 10% ao mês, com juros compostos.",
                &["R$ 120", "R$ 121", "R$ 210"],
            ),
            (Lesson::Interest, Question::Stuck) => ask(
                1,
                "Só um pedaço da conta: quanto é 10% de 110?",
                "Para achar 10%, ande uma casa com a vírgula: 110 vira 11.",
                &[],
            ),
            (Lesson::Interest, Question::Known) => ask(
                1,
                "Então vamos conferir e pular",
                "R$ 200 a 10% ao mês, juros compostos. Quanto dá depois de dois meses?",
                &[],
            ),
            (Lesson::Interest, Question::Deeper) => ask(
                2,
                "Sem fazer a conta: o que pesa mais, a taxa ou o tempo?",
                "Compare dobrar a taxa com dobrar o número de meses. Diga o que você acha e por quê.",
                &[],
            ),
            (Lesson::Guitar, Question::Quiz | Question::Review) => ask(
                1,
                "A troca atrasou no meio da música. O que fazer?",
                "Um palpite já ajuda. Errar aqui não conta contra você.",
                &[
                    "Parar até os dedos chegarem",
                    "Manter a batida e chegar no tempo seguinte",
                    "Bater mais rápido para compensar",
                ],
            ),
            (Lesson::Guitar, Question::Stuck) => ask(
                1,
                "Só um pedaço: a batida para enquanto os dedos mudam?",
                "Pense na mão direita contando 1, 2, 3, 4.",
                &["Sim", "Não"],
            ),
            (Lesson::Guitar, Question::Known) => ask(
                1,
                "Então vamos conferir e pular",
                "No acorde de Dó aberto, qual corda fica de fora da batida?",
                &[
                    "A primeira, a mais fina",
                    "A terceira",
                    "A sexta, a mais grossa",
                ],
            ),
            (Lesson::Guitar, Question::Deeper) => ask(
                2,
                "O que ajuda mais: treinar bem devagar ou no ritmo da música?",
                "Diga o que você acha e por quê.",
                &[],
            ),
        }
    }

    fn feedback(&mut self, question: Question, answer: &str) -> Reply {
        self.answered = Some(question);
        self.quiz_next = false;
        let right = check(self.lesson, question, answer) == Some(true);
        let (title, body): (&str, [&str; 2]) = match (self.lesson, question) {
            (Lesson::Interest, Question::Quiz) if right => (
                "Isso mesmo",
                [
                    "Os 10% são sempre sobre o valor que já cresceu. R$ 110 rendem R$ 11 e viram R$ 121.",
                    "Aquele R$ 1 a mais é o juro que veio do próprio juro.",
                ],
            ),
            (Lesson::Interest, Question::Quiz) => (
                "Quase: o segundo mês parte de R$ 110",
                [
                    "Os 10% agora são sobre R$ 110, então rendem R$ 11.",
                    "R$ 110 mais R$ 11 dá R$ 121.",
                ],
            ),
            (Lesson::Interest, Question::Review) => (
                if right {
                    "Você lembrou"
                } else {
                    "Vale relembrar este passo"
                },
                [
                    "No primeiro mês, R$ 100 viram R$ 110.",
                    "No segundo, os 10% são sobre R$ 110. O total é R$ 121.",
                ],
            ),
            (Lesson::Interest, Question::Stuck) => (
                if right {
                    "Isso mesmo: 10% de 110 é 11"
                } else {
                    "Quase: 10% de 110 é 11"
                },
                [
                    "Ande uma casa com a vírgula: 110 vira 11.",
                    "Somando aos R$ 110, o segundo mês termina em R$ 121.",
                ],
            ),
            (Lesson::Interest, Question::Known) => (
                if right {
                    "Isso mesmo: R$ 242"
                } else {
                    "Quase: o total é R$ 242"
                },
                [
                    "No primeiro mês, R$ 200 rendem R$ 20 e viram R$ 220.",
                    "No segundo, R$ 220 rendem R$ 22 e viram R$ 242.",
                ],
            ),
            (Lesson::Interest, Question::Deeper) => (
                "Compare com a sua ideia",
                [
                    "Com R$ 100: 10% ao mês por 20 meses dá cerca de R$ 673. Já 20% por 10 meses dá cerca de R$ 619.",
                    "Neste exemplo, dobrar o tempo rendeu mais do que dobrar a taxa.",
                ],
            ),
            (Lesson::Guitar, Question::Quiz | Question::Review) => (
                if right {
                    "Isso mesmo"
                } else {
                    "Quase: a batida continua"
                },
                [
                    "A mão direita segue no mesmo ritmo, sem parar e sem correr.",
                    "Os dedos chegam no tempo seguinte. Com calma, a troca fica mais curta.",
                ],
            ),
            (Lesson::Guitar, Question::Stuck) => (
                if right {
                    "Isso mesmo: a batida não para"
                } else {
                    "Quase: a batida não para"
                },
                [
                    "Os dedos mudam de lugar enquanto a mão direita continua contando.",
                    "Se precisar, bata as cordas soltas no último tempo.",
                ],
            ),
            (Lesson::Guitar, Question::Known) => (
                if right {
                    "Isso mesmo: a sexta corda fica de fora"
                } else {
                    "Quase: quem fica de fora é a sexta corda"
                },
                [
                    "No Dó aberto, a batida começa na quinta corda.",
                    "No Sol aberto, as seis cordas soam.",
                ],
            ),
            (Lesson::Guitar, Question::Deeper) => (
                "Compare com a sua ideia",
                [
                    "Bem devagar, dá para ver o caminho de cada dedo. No ritmo, você treina chegar a tempo.",
                    "Um jeito de juntar os dois: contar devagar, sem parar, e acelerar aos poucos.",
                ],
            ),
        };
        let at = if question == Question::Deeper { 2 } else { 1 };
        let step = self.step(Kind::Feedback, at, title, &body, &[]);
        with_visual(step, answering(self.lesson, question))
    }

    /// Says only what the learner really saw.
    fn end(&mut self) -> Reply {
        self.open = None;
        self.quiz_next = false;
        let (recap, next) = match self.lesson {
            Lesson::Interest => (
                match self.answered {
                    Some(Question::Quiz) => "Você viu por que R$ 100 viram R$ 121, e não R$ 120.",
                    Some(Question::Review) => "Você relembrou por que R$ 100 viram R$ 121.",
                    Some(Question::Stuck) => "Você viu que 10% de R$ 110 são R$ 11.",
                    Some(Question::Known) => "Você conferiu por que R$ 200 viram R$ 242.",
                    Some(Question::Deeper) => "Você comparou dobrar a taxa com dobrar o tempo.",
                    None if self.explained => {
                        "Você viu que, no segundo mês, os 10% partem de um valor maior."
                    }
                    None => "Tudo bem parar agora.",
                },
                "Quando voltar, começamos por: quanto tempo leva para o dinheiro dobrar.",
            ),
            Lesson::Guitar => (
                match self.answered {
                    Some(Question::Quiz | Question::Review) => {
                        "Você viu que a batida continua, mesmo quando a troca atrasa."
                    }
                    Some(Question::Stuck) => "Você viu que a mão direita não para durante a troca.",
                    Some(Question::Known) => "Você conferiu quais cordas soam no Dó.",
                    Some(Question::Deeper) => "Você pensou em como treinar a troca.",
                    None if self.explained => {
                        "Você viu que a batida segue enquanto os dedos trocam de acorde."
                    }
                    None => "Tudo bem parar agora.",
                },
                "Quando voltar, começamos por: trocar de Sol para Dó sem parar o ritmo.",
            ),
        };
        self.step(Kind::End, 1, "Pode parar aqui", &[recap, next], &[])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(demo: &mut Demo, ask: Ask) -> Step {
        match demo.reply(ask) {
            Reply::Step(step) => step,
            other => panic!("expected a step, got {other:?}"),
        }
    }

    fn answer(start: Ask, ask: Ask, text: &str) -> Step {
        let mut demo = Demo::default();
        demo.reply(start);
        demo.reply(ask);
        shown(&mut demo, Ask::Answer(text.into()))
    }

    fn start(topic: &str) -> Step {
        shown(
            &mut Demo::default(),
            Ask::Start {
                topic: topic.into(),
                minutes: 5,
            },
        )
    }

    #[test]
    fn every_question_has_its_own_feedback() {
        let after = |ask, text| answer(Ask::Resume(0), ask, text);
        let quiz = [
            after(Ask::Continue, "R$ 121"),
            after(Ask::Continue, "R$ 120"),
        ];
        for (ask, right, wrong, about) in [
            (Ask::Stuck, "11", "12", "10% de 110"),
            (Ask::Known, "242 reais", "240", "R$ 242"),
            (Ask::Deeper, "o tempo", "a taxa", "R$ 673"),
        ] {
            for text in [right, wrong] {
                let step = after(ask.clone(), text);
                assert_eq!(step.kind, Kind::Feedback);
                assert!(
                    quiz.iter()
                        .all(|q| q.title != step.title && q.body != step.body)
                );
                let words = format!("{} {}", step.title, step.body.join(" "));
                assert!(words.contains(about), "{words}");
            }
        }
        assert_ne!(after(Ask::Stuck, "11").title, after(Ask::Stuck, "12").title);
        assert_ne!(
            after(Ask::Known, "242").title,
            after(Ask::Known, "240").title
        );
        assert_eq!(after(Ask::Deeper, "o tempo"), after(Ask::Deeper, "a taxa"));
    }

    #[test]
    fn numbers_are_read_whole() {
        for right in ["R$ 121", "121", "121,00", "R$121.", "121 reais"] {
            assert!(says_number(right, "121"), "{right}");
        }
        for wrong in ["1210", "1.210", "121.000", "1,21", "120 ou 121", ""] {
            assert!(!says_number(wrong, "121"), "{wrong}");
        }
        let step = answer(Ask::Resume(0), Ask::Continue, "1210");
        assert!(step.title.starts_with("Quase"));
    }

    #[test]
    fn the_guitar_lesson_stays_on_the_guitar() {
        for ask in [Ask::Continue, Ask::Stuck, Ask::Known, Ask::Deeper] {
            let mut demo = Demo::default();
            let mut steps = vec![shown(&mut demo, Ask::Resume(1))];
            let question = shown(&mut demo, ask.clone());
            let mut answers = question.choices.clone();
            answers.push("não sei".into());
            steps.push(question);
            for text in answers {
                demo.reply(Ask::Resume(1));
                demo.reply(ask.clone());
                steps.push(shown(&mut demo, Ask::Answer(text)));
                steps.push(shown(&mut demo, Ask::Continue));
                assert_eq!(steps.last().map(|s| s.kind), Some(Kind::End));
            }
            let all = format!("{steps:?}").to_lowercase();
            assert!(!all.contains("juro") && !all.contains("r$"), "{all}");
        }
        let right = answer(
            Ask::Resume(1),
            Ask::Continue,
            "Manter a batida e chegar no tempo seguinte",
        );
        assert_eq!(right.title, "Isso mesmo");
        let wrong = answer(Ask::Resume(1), Ask::Continue, "Parar até os dedos chegarem");
        assert!(wrong.title.starts_with("Quase"));
    }

    #[test]
    fn a_typed_topic_picks_the_lesson() {
        for topic in ["violão", "VIOLAO", "Tocar Violão", "viola\u{303}o"] {
            assert_eq!(start(topic).title, "A batida não espera", "{topic}");
        }
        for (topic, fixed) in [("Juros", false), ("fotossíntese", true), ("violação", true)] {
            let step = start(topic);
            assert_eq!(step.title, "O juro também rende");
            assert_eq!(step.body[0] == FIXED_EXAMPLE, fixed, "{topic}");
        }
    }

    #[test]
    fn a_review_and_stray_answers_are_calm() {
        let mut demo = Demo::default();
        let question = shown(&mut demo, Ask::Review);
        assert!(question.review);
        let feedback = shown(&mut demo, Ask::Answer("R$ 121".into()));
        assert_eq!(feedback.title, "Você lembrou");
        assert_eq!(shown(&mut demo, Ask::Answer("oi".into())).kind, Kind::End);
        assert_eq!(shown(&mut demo, Ask::Answer("oi".into())).kind, Kind::End);
    }
}
