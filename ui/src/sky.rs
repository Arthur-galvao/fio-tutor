//! A topic as a constellation: where each idea sits, how it is drawn, and the
//! two screens built on it (the sky and the end of a session).
//!
//! The layout is a pure function of the sky, so a star never moves between
//! visits: the idea lit `i`th always takes place `i % 12`.

use rune::{
    Align, Color, El, Live, LiveRev, Shape, ShapeGradient as Gradient, StrokeStyle, canvas_with,
    canvas_with_live, col, el, row, text,
};
use tutor_core::lesson::{Ask, Step};
use tutor_core::sky::{Mission, Sky};

use crate::look::{
    BODY, LABEL, Look, SMALL, TITLE, ink, ink_soft, option, primary, quiet, rgb, thread,
};
use crate::state::State;

/// Narrower than this, the ideas go down one column.
pub const WIDE_MIN: f32 = 980.0;
const WIDE: f32 = 980.0;
const WIDE_HEIGHT: f32 = 686.0;
/// Places on the sky; one is kept for the next idea.
const PLACES: usize = 12;
const LABEL_WIDTH: f32 = 126.0;
const LINE: f32 = 18.0;
const ROW: f32 = 62.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Right,
    Left,
    Above,
    Below,
}

/// x, y, label side, label drop, the place its thread comes from, bow.
type Place = (f32, f32, Side, f32, Option<usize>, f32);

const SKY: [Place; PLACES] = [
    (98.0, 588.0, Side::Below, 0.0, None, 0.0),
    (150.0, 492.0, Side::Above, 0.0, Some(0), 14.0),
    (262.0, 538.0, Side::Below, 0.0, Some(1), -16.0),
    (352.0, 424.0, Side::Right, -16.0, Some(2), 14.0),
    (222.0, 344.0, Side::Left, 0.0, Some(3), 16.0),
    (368.0, 266.0, Side::Right, 12.0, Some(4), -20.0),
    (478.0, 526.0, Side::Below, 0.0, Some(2), -16.0),
    (478.0, 174.0, Side::Right, 0.0, Some(5), 12.0),
    (350.0, 170.0, Side::Left, 0.0, Some(7), -14.0),
    (386.0, 602.0, Side::Below, 0.0, Some(3), 14.0),
    (158.0, 170.0, Side::Left, 0.0, Some(4), -14.0),
    (182.0, 266.0, Side::Left, 0.0, Some(10), -14.0),
];

/// One idea on screen.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    /// Index in the sky's stars; `None` is the next idea.
    pub star: Option<usize>,
    pub at: [f32; 2],
    pub side: Side,
    /// x, y, width, height.
    pub label: [f32; 4],
    pub name: String,
    pub lines: Vec<String>,
    pub sub: Option<&'static str>,
    pub due: bool,
    pub fresh: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Link {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub bow: f32,
    /// Leads to the idea that is not lit yet.
    pub dotted: bool,
    /// Touches an idea lit today.
    pub hot: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub width: f32,
    pub height: f32,
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
    /// Lit ideas left out so the sky stays readable.
    pub hidden: usize,
}

/// Up to two lines of at most `width` characters, cut with an ellipsis.
fn lines(name: &str, width: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    let mut cut = false;
    for word in name.split_whitespace() {
        let size = word.chars().count();
        if !line.is_empty() && line.chars().count() + 1 + size > width {
            out.push(std::mem::take(&mut line));
        }
        if out.len() == 2 {
            cut = true;
            break;
        }
        if !line.is_empty() {
            line.push(' ');
        }
        if size > width {
            line.extend(word.chars().take(width - 1));
            line.push('…');
        } else {
            line.push_str(word);
        }
    }
    if !line.is_empty() {
        out.push(line);
    }
    if cut && let Some(last) = out.last_mut() {
        while last.chars().count() >= width {
            last.pop();
        }
        last.push('…');
    }
    out
}

/// What one idea says, before it has a place.
fn node(sky: &Sky, star: Option<usize>, end: bool, chars: usize) -> Node {
    let (name, sub, due, fresh) = match star {
        Some(i) => {
            let star = &sky.stars[i];
            let due = star.due && !end;
            let sub = match (due, end && star.fresh) {
                (true, _) => Some("vale revisar"),
                (_, true) => Some("acesa hoje"),
                _ => None,
            };
            (star.name.clone(), sub, due, star.fresh)
        }
        None => match &sky.next {
            Some(name) => (name.clone(), Some("próxima"), false, false),
            None => ("próxima ideia".into(), None, false, false),
        },
    };
    Node {
        star,
        at: [0.0; 2],
        side: Side::Right,
        label: [0.0; 4],
        lines: lines(&name, chars),
        name,
        sub,
        due,
        fresh,
    }
}

impl Node {
    fn label_height(&self) -> f32 {
        LINE * (self.lines.len() + usize::from(self.sub.is_some())) as f32
    }
}

/// The lit ideas on show: the newest, one place always left for the next.
fn shown(sky: &Sky) -> std::ops::Range<usize> {
    sky.stars.len().saturating_sub(PLACES - 1)..sky.stars.len()
}

pub fn wide(sky: &Sky, end: bool) -> Layout {
    // The end of a session leaves room below for what happened.
    let place = |[x, y]: [f32; 2]| {
        if end {
            [(x - 400.0) * 1.05 + 554.0, (y - 174.0) * 0.8 + 24.0]
        } else {
            [x, y]
        }
    };
    let mut at_place: [Option<usize>; PLACES] = [None; PLACES];
    let mut nodes = Vec::new();
    for star in shown(sky).map(Some).chain([None]) {
        let slot = star.unwrap_or(sky.stars.len()) % PLACES;
        let (x, y, side, drop, ..) = SKY[slot];
        let mut node = node(sky, star, end, 15);
        node.at = place([x, y]);
        node.side = side;
        let [x, y] = node.at;
        let height = node.label_height();
        let (left, top) = match side {
            Side::Right => (x + 20.0, y - 9.0 + drop),
            Side::Left => (x - 20.0 - LABEL_WIDTH, y - 9.0),
            Side::Above => (x - LABEL_WIDTH / 2.0, y - 18.0 - height),
            Side::Below => (x - LABEL_WIDTH / 2.0, y + 18.0),
        };
        node.label = [left, top, LABEL_WIDTH, height];
        at_place[slot] = Some(nodes.len());
        nodes.push(node);
    }
    let mut links = Vec::new();
    for (slot, index) in at_place.iter().enumerate() {
        let (Some(to), (.., Some(parent), bow)) = (index, SKY[slot]) else {
            continue;
        };
        let Some(from) = at_place[parent] else {
            continue;
        };
        let (from, to) = (&nodes[from], &nodes[*to]);
        // The only thread into or out of the unlit idea is the dotted one.
        if from.star.is_none() {
            continue;
        }
        links.push(Link {
            a: from.at,
            b: to.at,
            bow,
            dotted: to.star.is_none(),
            hot: from.fresh || to.fresh,
        });
    }
    let height = if end {
        nodes
            .iter()
            .map(|n| (n.label[1] + n.label[3]).max(n.at[1] + 24.0))
            .fold(0.0, f32::max)
            + 8.0
    } else {
        WIDE_HEIGHT
    };
    Layout {
        width: WIDE,
        height,
        nodes,
        links,
        hidden: shown(sky).start,
    }
}

/// One column, for windows too narrow to hold the sky and the panel.
pub fn column(sky: &Sky, end: bool, width: f32) -> Layout {
    let chars = (((width - 92.0) / 8.5) as usize).max(12);
    let mut nodes = Vec::new();
    for (row, star) in shown(sky).map(Some).chain([None]).enumerate() {
        let mut node = node(sky, star, end, chars);
        let slot = star.unwrap_or(sky.stars.len());
        node.at = [
            if slot.is_multiple_of(2) { 28.0 } else { 62.0 },
            30.0 + row as f32 * ROW,
        ];
        node.label = [84.0, node.at[1] - 18.0, width - 92.0, node.label_height()];
        nodes.push(node);
    }
    let links = nodes
        .windows(2)
        .map(|pair| Link {
            a: pair[0].at,
            b: pair[1].at,
            bow: 8.0,
            dotted: pair[1].star.is_none(),
            hot: pair[0].fresh || pair[1].fresh,
        })
        .collect();
    Layout {
        width,
        height: nodes.len() as f32 * ROW + 4.0,
        nodes,
        links,
        hidden: shown(sky).start,
    }
}

/// A point `u` of the way along a thread; `strand` runs from -1 to 1 across it.
pub fn curve(link: &Link, strand: f32, u: f32) -> [f32; 2] {
    let [ax, ay] = link.a;
    let [dx, dy] = [link.b[0] - ax, link.b[1] - ay];
    let length = dx.hypot(dy).max(1.0);
    let swell = (std::f32::consts::PI * u).sin();
    let twist = if link.dotted {
        0.0
    } else {
        strand * 7.0 * swell * (u * 7.0 + ax).sin()
    };
    let aside = swell * link.bow + twist;
    [
        ax + dx * u - dy / length * aside,
        ay + dy * u + dx / length * aside,
    ]
}

// ---- drawing ----

fn circle([x, y]: [f32; 2], radius: f32) -> Vec<[f32; 2]> {
    (0..32)
        .map(|i| {
            let angle = i as f32 / 32.0 * std::f32::consts::TAU;
            [x + radius * angle.cos(), y + radius * angle.sin()]
        })
        .collect()
}

/// Dust and threads, which never change.
fn behind(layout: &Layout) -> Shape {
    let mut shape = Shape::new();
    let mut seed = 7_u64;
    let mut random = || {
        seed = seed * 16_807 % 2_147_483_647;
        (seed - 1) as f32 / 2_147_483_646.0
    };
    for _ in 0..130 {
        let at = [random() * layout.width, 6.0 + random() * layout.height];
        let radius = 0.35 + random() * 0.75;
        let alpha = 0.08 + random() * 0.26;
        shape = shape.fill(circle(at, radius), ink().alpha(alpha));
    }
    for link in &layout.links {
        if link.dotted {
            let points: Vec<_> = (4..=54)
                .map(|i| curve(link, 0.0, i as f32 / 60.0))
                .collect();
            shape = shape.stroke_styled(
                points,
                false,
                1.6,
                StrokeStyle::new().with_dash_array([2.0, 7.0]),
                thread().alpha(0.7),
            );
            continue;
        }
        let tint = if link.hot {
            rgb(0xffd0b0)
        } else {
            rgb(0xffbe96)
        };
        let gain = if link.hot { 1.1 } else { 0.85 };
        let points = |strand: f32| -> Vec<_> {
            (0..=60)
                .map(|i| curve(link, strand, i as f32 / 60.0))
                .collect()
        };
        shape = shape.stroke(points(0.0), 7.0, tint.alpha(0.05 * gain));
        for s in 0..5 {
            let middle = s == 2;
            shape = shape.stroke(
                points(s as f32 / 2.0 - 1.0),
                if middle { 1.5 } else { 0.9 },
                tint.alpha(if middle { 0.62 } else { 0.24 } * gain),
            );
        }
    }
    shape
}

fn strength(node: &Node, end: bool) -> (f32, bool) {
    let old = end && !node.fresh;
    let big = match (end, node.fresh) {
        (true, true) => 1.7,
        (false, true) => 1.2,
        _ => 1.0,
    };
    (big, old)
}

/// The breathing light around each star and the ring of a due one.
fn halos(nodes: &[Node], end: bool, t: f32, mut shape: Shape) -> Shape {
    for (i, node) in nodes.iter().enumerate() {
        let tint = rgb(0xffbe96);
        let (radius, alpha) = match node.star {
            Some(_) => {
                let (big, old) = strength(node, end);
                let breath = 1.0 + 0.06 * (t * 1.3 + i as f32 * 2.0).sin();
                (34.0 * big * breath, if old { 0.3 } else { 0.72 })
            }
            None => (26.0, 0.24),
        };
        shape = shape.fill_gradient(
            circle(node.at, radius),
            Gradient::radial(
                node.at,
                radius,
                [
                    (0.0, tint.alpha(alpha)),
                    (0.35, tint.alpha(alpha * 0.28)),
                    (1.0, tint.alpha(0.0)),
                ],
            ),
        );
        if node.due {
            let alpha = 0.8 + 0.2 * (t * 1.6 + i as f32).sin();
            shape = shape.stroke_styled(
                circle(node.at, 12.5),
                true,
                1.6,
                StrokeStyle::new(),
                rgb(0x86ded4).alpha(alpha),
            );
        }
    }
    shape
}

/// The bright heart of each star: it never dims.
fn hearts(nodes: &[Node], end: bool) -> Shape {
    let mut shape = Shape::new();
    for node in nodes {
        let [x, y] = node.at;
        if node.star.is_none() {
            shape = shape.stroke_styled(
                circle(node.at, 7.0),
                true,
                1.8,
                StrokeStyle::new(),
                thread(),
            );
            continue;
        }
        let (big, old) = strength(node, end);
        let reach = 17.0 * big;
        let light = rgb(0xfff0e1);
        let flare = |from: [f32; 2], to: [f32; 2]| {
            Gradient::linear(
                from,
                to,
                [
                    (0.0, light.alpha(0.0)),
                    (0.5, light.alpha(if old { 0.5 } else { 0.95 })),
                    (1.0, light.alpha(0.0)),
                ],
            )
        };
        shape = shape
            .fill_gradient(
                vec![
                    [x - reach, y - 0.65],
                    [x + reach, y - 0.65],
                    [x + reach, y + 0.65],
                    [x - reach, y + 0.65],
                ],
                flare([x - reach, y], [x + reach, y]),
            )
            .fill_gradient(
                vec![
                    [x - 0.65, y - reach],
                    [x + 0.65, y - reach],
                    [x + 0.65, y + reach],
                    [x - 0.65, y + reach],
                ],
                flare([x, y - reach], [x, y + reach]),
            )
            .fill(
                circle(node.at, if old { 3.8 } else { 4.6 * big.sqrt() }),
                rgb(0xfffaf2),
            );
    }
    shape
}

/// A child of the drawing, placed by its top left corner.
fn placed(child: El, x: f32, y: f32, layout: &Layout) -> El {
    child.absolute_frac(x / layout.width, y / layout.height)
}

/// The drawing and the names of the ideas, at the size of the layout.
fn constellation(layout: &Layout, end: bool, rev: &LiveRev, clock: Live<f32>) -> El {
    let [width, height] = [layout.width, layout.height];
    let still = layout.clone();
    let under = canvas_with(move |_, _| behind(&still));
    let nodes = layout.nodes.clone();
    let light = canvas_with_live(rev, move |_, _, shape| {
        halos(&nodes, end, clock.get(), shape)
    });
    let nodes = layout.nodes.clone();
    let over = canvas_with(move |_, _| hearts(&nodes, end));
    let mut sky = el().size(width, height).shrink_by(0.0);
    for layer in [under, light, over] {
        sky = sky.child(placed(layer, 0.0, 0.0, layout).size(width, height));
    }
    for node in &layout.nodes {
        let [x, y, w, h] = node.label;
        let said = match node.sub {
            Some(sub) => format!("{}, {sub}", node.name),
            None => node.name.clone(),
        };
        let align = match node.side {
            Side::Left => Align::End,
            Side::Above | Side::Below => Align::Center,
            Side::Right => Align::Start,
        };
        // A layout without sides is the single column: everything reads left.
        let align = if layout.width < WIDE {
            Align::Start
        } else {
            align
        };
        let line = |words: &str, color: Color, style| {
            text(words)
                .font(style)
                .color(color)
                .align(align)
                .w_full()
                .h(LINE)
                .shrink_by(0.0)
        };
        let quiet_name = node.star.is_none();
        let sub_color = if node.due { rgb(0x86ded4) } else { thread() };
        let key = node
            .star
            .map_or_else(|| "next-star".to_owned(), |i| format!("star-{i}"));
        let words = col()
            .key(key)
            .role("img")
            .label(said)
            .size(w, h)
            .children(node.lines.iter().map(|words| {
                let color = if quiet_name { ink_soft() } else { ink() };
                line(words, color, LABEL)
            }))
            .children(node.sub.map(|sub| line(sub, sub_color, SMALL)));
        sky = sky.child(placed(words, x, y, layout));
    }
    sky
}

// ---- words ----

/// "Violão" reads "violão" inside a sentence; "SQL" stays as it is.
fn inside_a_sentence(topic: &str) -> String {
    let short: String = if topic.chars().count() > 60 {
        topic.chars().take(59).chain(['…']).collect()
    } else {
        topic.to_owned()
    };
    let mut chars = short.chars();
    match (chars.next(), chars.clone().next()) {
        (Some(first), Some(second)) if second.is_lowercase() => {
            first.to_lowercase().chain(chars).collect()
        }
        _ => short,
    }
}

/// "A", "A e B", "A, B e C".
fn list(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [start @ .., last] => format!("{} e {last}", start.join(", ")),
    }
}

fn count_line(lit: usize, hidden: usize) -> String {
    let mut line = match lit {
        0 => "Nenhuma ideia acesa ainda. Uma acende quando você acerta sem ajuda.".to_owned(),
        1 => "1 ideia acesa, acertada sem ajuda.".to_owned(),
        n => format!("{n} ideias acesas, todas acertadas sem ajuda."),
    };
    if hidden > 0 {
        line.push_str(&format!(
            " Aqui aparecem as {} mais novas, e mais {hidden}.",
            lit - hidden
        ));
    }
    line
}

/// The title and the line under it, once a session ends.
pub fn ending(sky: &Sky) -> (String, String) {
    let fresh: Vec<&str> = sky
        .stars
        .iter()
        .filter(|star| star.fresh)
        .map(|star| star.name.as_str())
        .collect();
    let title = match fresh.len() {
        0 if sky.practiced => "Hoje você praticou".to_owned(),
        0 => "Por hoje é isso".to_owned(),
        1 => "Hoje você acendeu 1 ideia".to_owned(),
        n => format!("Hoje você acendeu {n} ideias"),
    };
    let mut line = match fresh.len() {
        0 => String::new(),
        1 => format!("{}, sem ajuda.", fresh[0]),
        2 => format!("{}, as duas sem ajuda.", list(&fresh)),
        3 | 4 => format!("{}, todas sem ajuda.", list(&fresh)),
        _ => "Todas sem ajuda.".to_owned(),
    };
    let more = match (&sky.next, fresh.is_empty()) {
        (Some(next), false) => format!(" A próxima é {next}."),
        (Some(next), true) => format!("Ainda dá para acender {next}, quando você quiser."),
        (None, true) if sky.practiced => "O que você praticou fica guardado.".to_owned(),
        _ => String::new(),
    };
    line.push_str(&more);
    (title, line.trim().to_owned())
}

/// A name short enough for a button or a mission.
fn short(name: &str) -> String {
    if name.chars().count() <= 26 {
        return name.to_owned();
    }
    let cut: String = name.chars().take(25).collect();
    format!("{}…", cut.trim_end())
}

/// What a mission is called and what it asks of the learner.
pub fn mission_words(sky: &Sky, mission: Mission, minutes: u8) -> (String, String) {
    match mission {
        Mission::NewIdea => (
            sky.next.as_ref().map_or_else(
                || "Aprender uma ideia nova".to_owned(),
                |next| format!("Acender {}", short(next)),
            ),
            format!("Ideia nova, {minutes} min"),
        ),
        Mission::Review => {
            let cut: Vec<String> = sky.due.iter().map(|name| short(name)).collect();
            let names: Vec<&str> = cut.iter().map(String::as_str).collect();
            let count = match names.len() {
                1 => "1 ideia".to_owned(),
                n => format!("{n} ideias"),
            };
            (
                format!("Relembrar {count}"),
                format!("{}, sem IA", list(&names)),
            )
        }
        Mission::Challenge => {
            let cut: Vec<String> = sky.challenge().into_iter().map(short).collect();
            let names: Vec<&str> = cut.iter().map(String::as_str).collect();
            (
                format!("Desafio: {} seguidos", list(&names)),
                format!("Mais difícil e sem pistas, {minutes} min"),
            )
        }
    }
}

// ---- screens ----

fn heading(words: &str) -> El {
    text(words)
        .key("title")
        .font(TITLE)
        .color(ink())
        .w_full()
        .wrap()
        .role("heading")
}

fn sentence(words: &str) -> El {
    text(words).font(BODY).color(ink_soft()).w_full().wrap()
}

fn go(sky: &Sky, minutes: u8, mission: Mission) -> Ask {
    Ask::Mission {
        topic: sky.topic.clone(),
        minutes,
        mission,
    }
}

/// "O que você quer fazer hoje?"
fn panel(s: &State, sky: &Sky) -> El {
    let missions = sky.missions();
    let picked = s.mission.min(missions.len() - 1);
    let options = missions.iter().enumerate().map(|(i, &mission)| {
        let (name, about) = mission_words(sky, mission, s.minutes);
        let on = i == picked;
        let e = option()
            .key(format!("mission-{i}"))
            .role("radio")
            .checked(on)
            .label(format!("{name}. {about}"))
            .child(text(&*name).font(LABEL).color(ink()).w_full().wrap())
            .child(text(&*about).font(SMALL).color(ink_soft()).w_full().wrap())
            .on_press(move |s: &mut State| s.mission = i);
        if on {
            e.fill(Color::WHITE.alpha(0.17))
                .border(1.0, thread().alpha(0.85))
        } else {
            e
        }
    });
    let ask = go(sky, s.minutes, missions[picked]);
    let begin = primary(
        if s.busy() {
            "Preparando…"
        } else {
            "Começar"
        },
        !s.busy(),
    )
    .key("begin")
    .align(Align::Center)
    .w_full()
    .on_press(move |s: &mut State| s.ask(ask.clone()));
    col()
        .gap(9.0)
        .child(
            text("O que você quer fazer hoje?")
                .font(rune::TextStyle::new(19.0, 600.0).lh(26.0))
                .color(ink())
                .w_full()
                .wrap()
                .role("heading")
                .pb(4.0),
        )
        .children(options)
        .child(col().w_full().pt(6.0).child(begin))
        .children(s.waiting_for_lesson().then(|| {
            row()
                .justify_center()
                .child(quiet("Cancelar").key("give-up").on_press(State::give_up))
        }))
}

/// What happened today, and the two ways on.
fn summary(s: &State, sky: &Sky, step: &Step, narrow: bool) -> El {
    let (title, line) = ending(sky);
    let stop = primary("Parar por hoje", true)
        .key("leave")
        .on_press(State::leave);
    let more = sky.next.as_ref().map(|next| {
        let ask = go(sky, s.minutes, Mission::NewIdea);
        let label = if s.busy() {
            "Preparando…".to_owned()
        } else {
            format!("Acender {}", short(next))
        };
        quiet(&label)
            .key("light-next")
            .color(thread())
            .on_press(move |s: &mut State| s.ask(ask.clone()))
    });
    let ways = if narrow {
        col().gap(8.0).items_center().child(stop).children(more)
    } else {
        row().gap(10.0).center_y().child(stop).children(more)
    };
    let mut page = col().gap(12.0).child(heading(&title));
    if !line.is_empty() {
        page = page.child(sentence(&line));
    }
    // The tutor's own closing words come after the buttons, so the way out
    // stays on screen without scrolling.
    let words = step
        .body
        .first()
        .map(|words| text(&**words).font(SMALL).color(ink_soft()).w_full().wrap());
    page.child(ways.pt(8.0)).children(words)
}

/// The sky of a topic, or with `end` the close of a session.
pub fn page(s: &State, sky: &Sky, end: Option<&Step>, look: Look, window: f32) -> El {
    let narrow = window < WIDE_MIN;
    let layout = if narrow {
        column(sky, end.is_some(), (window - 28.0).min(600.0))
    } else {
        wide(sky, end.is_some())
    };
    let drawing = constellation(&layout, end.is_some(), &s.twinkle, s.backdrop.clock());
    let title = col()
        .gap(4.0)
        .child(heading(&format!(
            "Seu céu de {}",
            inside_a_sentence(&sky.topic)
        )))
        .child(sentence(&count_line(sky.stars.len(), layout.hidden)));
    let sheet = |inside: El, key: &'static str| {
        look.glass(col(), 30.0)
            .key(key)
            .padding(if look.narrow { 20.0 } else { 24.0 })
            .shrink_by(0.0)
            .child(inside)
    };
    let width = layout.width;
    match (end, narrow) {
        (None, false) => {
            let title = placed(title.w(520.0), 40.0, 18.0, &layout);
            let side = sheet(panel(s, sky), "sheet").w(318.0);
            let side = placed(side, 634.0, 112.0, &layout);
            drawing.child(title).child(side)
        }
        (None, true) => col()
            .w(width)
            .gap(16.0)
            .child(title)
            .child(drawing)
            .child(sheet(panel(s, sky), "sheet").w_full()),
        (Some(step), false) => col()
            .w(width)
            .items_center()
            .gap(12.0)
            .child(drawing)
            .child(sheet(summary(s, sky, step, false), "sheet").w(600.0)),
        // Narrow: what happened comes first, so the way out is on screen.
        (Some(step), true) => col()
            .w(width)
            .gap(16.0)
            .child(sheet(summary(s, sky, step, true), "sheet").w_full())
            .child(drawing),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tutor_core::sky::Star;

    fn sky(lit: usize, next: bool) -> Sky {
        Sky {
            topic: "Violão".into(),
            stars: (0..lit)
                .map(|i| Star {
                    name: format!("Reconhecimento extraordinariamente demorado de acordes {i}"),
                    due: i % 2 == 0,
                    fresh: i % 3 == 0,
                })
                .collect(),
            next: next.then(|| "Inconstitucionalissimamente".into()),
            due: Vec::new(),
            practiced: true,
        }
    }

    fn overlap(a: [f32; 4], b: [f32; 4]) -> bool {
        a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
    }

    fn check(layout: &Layout, what: &str) {
        for (i, a) in layout.nodes.iter().enumerate() {
            let [x, y, w, h] = a.label;
            assert!(
                x >= 0.0 && y >= 0.0 && x + w <= layout.width && y + h <= layout.height,
                "{what}: {:?} leaves the sky",
                a.label
            );
            for b in &layout.nodes[i + 1..] {
                assert!(!overlap(a.label, b.label), "{what}: names overlap");
                assert!(a.at != b.at, "{what}: stars overlap");
            }
        }
        for link in &layout.links {
            for step in 0..=60 {
                let [x, y] = curve(link, 0.0, step as f32 / 60.0);
                for node in &layout.nodes {
                    let [lx, ly, w, h] = node.label;
                    // Only the middle of a name's box holds its letters.
                    let inner = [lx + 4.0, ly + 3.0, w - 8.0, h - 6.0];
                    assert!(
                        !overlap(inner, [x, y, 0.5, 0.5]),
                        "{what}: a thread crosses {}",
                        node.name
                    );
                }
            }
        }
    }

    #[test]
    fn names_never_overlap_nor_get_crossed_at_any_size() {
        for lit in 0..=40 {
            for next in [true, false] {
                for end in [false, true] {
                    let sky = sky(lit, next);
                    let layout = wide(&sky, end);
                    check(&layout, &format!("wide, {lit} lit, end {end}"));
                    if !end {
                        for node in &layout.nodes {
                            let [x, y, w, _] = node.label;
                            assert!(x + w <= 634.0, "under the panel");
                            assert!(x >= 570.0 || y >= 150.0, "under the title");
                        }
                    }
                    for width in [392.0, 600.0] {
                        check(&column(&sky, end, width), &format!("{width}, {lit}, {end}"));
                    }
                }
            }
        }
    }

    #[test]
    fn a_star_keeps_its_place_and_many_ideas_are_counted() {
        let at = |lit: usize, star: usize| {
            let layout = wide(&sky(lit, true), false);
            let found = layout.nodes.iter().find(|n| n.star == Some(star));
            found.map(|n| n.at)
        };
        for lit in 1..30 {
            assert_eq!(at(lit, lit - 1), at(lit + 5, lit - 1), "{lit}");
        }
        let many = wide(&sky(25, true), false);
        assert_eq!((many.nodes.len(), many.hidden), (12, 14));
        assert_eq!(wide(&sky(7, true), false).hidden, 0);
        assert_eq!(wide(&sky(0, false), false).nodes[0].name, "próxima ideia");
    }

    #[test]
    fn long_names_fit_two_lines() {
        assert_eq!(lines("Acorde de Sol", 15), ["Acorde de Sol"]);
        let long = lines("Trocar de Sol para Dó sem parar o ritmo da música", 15);
        assert_eq!(long.len(), 2);
        assert!(long[1].ends_with('…') && long.iter().all(|l| l.chars().count() <= 15));
        assert_eq!(
            lines("Inconstitucionalissimamente", 15),
            ["Inconstitucion…"]
        );
    }

    #[test]
    fn the_end_is_true_and_kind_for_any_count() {
        let mut s = sky(0, true);
        s.next = Some("Acorde de Sol".into());
        assert_eq!(ending(&s).0, "Hoje você praticou");
        assert!(ending(&s).1.contains("quando você quiser"));
        s.practiced = false;
        assert_eq!(ending(&s).0, "Por hoje é isso");
        s = sky(1, false);
        assert_eq!(ending(&s).0, "Hoje você acendeu 1 ideia");
        s = sky(4, false);
        assert_eq!(ending(&s).0, "Hoje você acendeu 2 ideias");
        assert!(ending(&s).1.ends_with("as duas sem ajuda."));
        assert_eq!(count_line(1, 0), "1 ideia acesa, acertada sem ajuda.");
        assert_eq!(inside_a_sentence("Violão"), "violão");
        assert_eq!(inside_a_sentence("SQL"), "SQL");
    }
}
