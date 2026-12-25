//! A topic as a constellation: where each idea sits, how it is drawn, and the
//! two screens built on it (the sky and the end of a session).
//!
//! The layout is a pure function of the sky, so a star never moves between
//! visits: the idea lit `i`th always takes place `i % 12`.

use rune::{
    Align, Color, El, Live, LiveRev, Shape, ShapeGradient as Gradient, StrokeStyle, TextStyle,
    canvas_with, canvas_with_live, col, el, row, text,
};
use tutor_core::lesson::Ask;
use tutor_core::sky::{Mission, Sky};

use crate::look::{
    BODY, LABEL, Look, SMALL, TITLE, ink, ink_soft, option, primary, quiet, rgb, thread,
};
use crate::state::State;
use crate::view::{press, press_and_wait, press_give_up};

/// Narrower than this, the ideas go down one column.
pub const WIDE_MIN: f32 = 980.0;
const WIDE: f32 = 980.0;
const WIDE_HEIGHT: f32 = 686.0;
/// Places on the sky; one is kept for the next idea.
const PLACES: usize = 12;
const LABEL_WIDTH: f32 = 126.0;
const LINE: f32 = 18.0;
const NAME: TextStyle = TextStyle::new(13.0, 550.0).lh(LINE);
const NOTE: TextStyle = TextStyle::new(13.0, 450.0).lh(LINE);
/// Characters of a name that fit beside a star on one line.
const BESIDE: usize = 17;
/// Where a lone star, or the first idea still to light, sits.
const LONE: [f32; 2] = [310.0, 336.0];
const LONE_END: [f32; 2] = [490.0, 148.0];
/// The page centres the drawing, so a sky with no lit star sits higher in it.
const EMPTY_END: [f32; 2] = [490.0, 60.0];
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
    (352.0, 424.0, Side::Right, -14.0, Some(2), 14.0),
    (222.0, 344.0, Side::Left, 0.0, Some(3), 16.0),
    (368.0, 266.0, Side::Right, 12.0, Some(4), -20.0),
    (478.0, 526.0, Side::Below, 0.0, Some(3), -16.0),
    (478.0, 174.0, Side::Right, 0.0, Some(5), 12.0),
    (350.0, 170.0, Side::Left, 0.0, Some(7), -14.0),
    (386.0, 602.0, Side::Below, 0.0, Some(3), 14.0),
    (158.0, 170.0, Side::Left, 0.0, Some(4), 14.0),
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
    /// Whether the name is written beside the star.
    pub named: bool,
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

/// The name in at most two lines of `width` characters, without cutting words.
fn wrapped(name: &str, width: usize) -> Option<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for word in name.split_whitespace() {
        let size = word.chars().count();
        if size > width {
            return None;
        }
        match out.last_mut() {
            Some(line) if line.chars().count() + 1 + size <= width => {
                line.push(' ');
                line.push_str(word);
            }
            _ => out.push(word.to_owned()),
        }
    }
    (out.len() <= 2).then_some(out)
}

/// At most `max` characters, cut in the middle: names often differ only at the
/// end.
fn middle(name: &str, max: usize) -> String {
    let all: Vec<char> = name.chars().collect();
    if all.len() <= max {
        return name.to_owned();
    }
    let mut tail = String::new();
    for word in name.split_whitespace().rev() {
        let size = word.chars().count() + tail.chars().count() + usize::from(!tail.is_empty());
        if size > (max / 3).max(9).min(max / 2) {
            break;
        }
        tail = if tail.is_empty() {
            word.to_owned()
        } else {
            format!("{word} {tail}")
        };
    }
    let gap = if tail.is_empty() { "" } else { " " };
    if tail.is_empty() {
        tail = all[all.len() - (max / 3).min(5)..].iter().collect();
    }
    let room = max.saturating_sub(tail.chars().count() + 1 + gap.len());
    let mut head: String = all[..room].iter().collect();
    // One or two letters of a word say nothing.
    if all[room] != ' '
        && let Some((words, part)) = head.rsplit_once(' ')
        && part.chars().count() < 3
    {
        head = words.to_owned();
    }
    format!("{}…{gap}{tail}", head.trim_end())
}

/// Up to two lines of at most `width` characters.
fn lines(name: &str, width: usize) -> Vec<String> {
    let longest = width * 2 + 1;
    (6..=longest)
        .rev()
        .find_map(|max| wrapped(&middle(name, max), width))
        .unwrap_or_else(|| vec![middle(name, width)])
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
        named: true,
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
        let mut node = node(sky, star, end, BESIDE);
        node.at = place([x, y]);
        node.side = side;
        let [x, y] = node.at;
        let height = node.label_height();
        let (left, top) = match side {
            // A name raised beside its star grows upward as it gets longer.
            Side::Right if drop < 0.0 => (x + 20.0, y - 9.0 + drop - (height - LINE)),
            Side::Right => (x + 20.0, y - 9.0 + drop),
            Side::Left => (x - 20.0 - LABEL_WIDTH, y - 9.0),
            Side::Above => (x - LABEL_WIDTH / 2.0, y - 18.0 - height),
            Side::Below => (x - LABEL_WIDTH / 2.0, y + 18.0),
        };
        node.label = [left, top, LABEL_WIDTH, height];
        at_place[slot] = Some(nodes.len());
        nodes.push(node);
    }
    if sky.stars.len() <= 1 {
        let at = match (end, sky.stars.is_empty()) {
            (false, _) => LONE,
            (true, false) => LONE_END,
            (true, true) => EMPTY_END,
        };
        centre(&mut nodes, at);
    }
    if end {
        unname_the_oldest(&mut nodes);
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
        // The only thread into or out of the unlit idea is the dotted one,
        // chosen below.
        if from.star.is_none() || to.star.is_none() {
            continue;
        }
        links.push(Link {
            a: from.at,
            b: to.at,
            bow,
            dotted: false,
            hot: from.fresh || to.fresh,
        });
    }
    join_the_groups(&nodes, &mut links);
    links.extend(to_the_next(&nodes, &links));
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

/// Moves the group so the middle of its stars lands on `at`.
fn centre(nodes: &mut [Node], at: [f32; 2]) {
    let middle = |axis: usize| {
        let all = nodes.iter().map(|n| n.at[axis]);
        let low = all.clone().fold(f32::MAX, f32::min);
        (low + all.fold(f32::MIN, f32::max)) / 2.0
    };
    let shift = [at[0] - middle(0), at[1] - middle(1)];
    for node in nodes {
        node.at = [node.at[0] + shift[0], node.at[1] + shift[1]];
        node.label[0] += shift[0];
        node.label[1] += shift[1];
    }
}

/// At the end only today's ideas, the next one and the two newest older ones
/// keep their names.
fn unname_the_oldest(nodes: &mut [Node]) {
    let mut older = 0;
    for node in nodes.iter_mut().rev() {
        if node.star.is_none() || node.fresh {
            continue;
        }
        older += 1;
        if older > 2 {
            let [x, y] = node.at;
            node.named = false;
            node.label = [x - 8.0, y - 8.0, 16.0, 16.0];
        }
    }
}

/// Whether two threads cross away from the stars they join.
fn cross(one: &Link, other: &Link) -> bool {
    let joined = [one.a, one.b]
        .iter()
        .any(|end| *end == other.a || *end == other.b);
    let turn = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    };
    let points = |link: &Link| -> Vec<[f32; 2]> {
        (0..=24)
            .map(|i| curve(link, 0.0, i as f32 / 24.0))
            .collect()
    };
    let (one_points, other_points) = (points(one), points(other));
    !joined
        && one_points.windows(2).any(|p| {
            other_points.windows(2).any(|q| {
                turn(p[0], p[1], q[0]) * turn(p[0], p[1], q[1]) < 0.0
                    && turn(q[0], q[1], p[0]) * turn(q[0], q[1], p[1]) < 0.0
            })
        })
}

/// How close a thread may pass to a star it does not join.
const CLEAR: f32 = 16.0;

/// Whether a thread keeps away from other stars, names and threads.
fn is_clear(link: &Link, nodes: &[Node], links: &[Link]) -> bool {
    let along = (0..=60).map(|i| curve(link, 0.0, i as f32 / 60.0));
    let free = along.into_iter().all(|[x, y]| {
        nodes.iter().all(|node| {
            let own = node.at == link.a || node.at == link.b;
            let [left, top, width, height] = node.label;
            let inside = node.named
                && x > left + 2.0
                && x < left + width - 2.0
                && y > top + 1.0
                && y < top + height - 1.0;
            !inside && (own || (x - node.at[0]).hypot(y - node.at[1]) >= CLEAR)
        })
    });
    free && !links.iter().any(|other| cross(link, other))
}

/// The bows a thread may take to find a clear way, in order of preference.
const BOWS: [f32; 11] = [
    14.0, -14.0, 28.0, -28.0, 0.0, 48.0, -48.0, 72.0, -72.0, 100.0, -100.0,
];

/// Which lit stars `links` join together, as one group number for each node.
fn groups(nodes: &[Node], links: &[Link]) -> Vec<usize> {
    let mut group: Vec<usize> = (0..nodes.len()).collect();
    for link in links.iter().filter(|link| !link.dotted) {
        let of = |at: [f32; 2]| nodes.iter().position(|n| n.at == at);
        if let (Some(a), Some(b)) = (of(link.a), of(link.b)) {
            let (keep, gone) = (group[a], group[b]);
            for other in &mut group {
                if *other == gone {
                    *other = keep;
                }
            }
        }
    }
    group
}

/// Once older ideas leave the sky, their threads go with them. Ties what is
/// left back together by the shortest clear ways.
fn join_the_groups(nodes: &[Node], links: &mut Vec<Link>) {
    let lit = || (0..nodes.len()).filter(|&i| nodes[i].star.is_some());
    loop {
        let group = groups(nodes, links);
        let mut pairs: Vec<(usize, usize)> = lit()
            .flat_map(|a| lit().map(move |b| (a, b)))
            .filter(|&(a, b)| a < b && group[a] != group[b])
            .collect();
        let apart = |&(a, b): &(usize, usize)| {
            let [ax, ay] = nodes[a].at;
            (nodes[b].at[0] - ax).hypot(nodes[b].at[1] - ay)
        };
        pairs.sort_by(|one, other| apart(one).total_cmp(&apart(other)));
        let found = pairs.iter().find_map(|&(a, b)| {
            BOWS.iter()
                .map(|&bow| Link {
                    a: nodes[a].at,
                    b: nodes[b].at,
                    bow,
                    dotted: false,
                    hot: nodes[a].fresh || nodes[b].fresh,
                })
                .find(|link| is_clear(link, nodes, links))
        });
        match found {
            Some(link) => links.push(link),
            None => return,
        }
    }
}

/// The dotted thread, from the lit star nearest to the next idea that has a
/// clear way there.
fn to_the_next(nodes: &[Node], links: &[Link]) -> Option<Link> {
    let next = nodes.iter().find(|n| n.star.is_none())?;
    let mut lit: Vec<&Node> = nodes.iter().filter(|n| n.star.is_some()).collect();
    let away = |n: &Node| (n.at[0] - next.at[0]).hypot(n.at[1] - next.at[1]);
    lit.sort_by(|a, b| away(a).total_cmp(&away(b)));
    let ways = |from: &Node| {
        let (a, b, hot) = (from.at, next.at, from.fresh);
        BOWS.map(|bow| Link {
            a,
            b,
            bow,
            dotted: true,
            hot,
        })
    };
    lit.iter()
        .flat_map(|from| ways(from))
        .find(|link| is_clear(link, nodes, links))
        .or_else(|| lit.first().map(|from| ways(from)[0]))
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
                tint.alpha(if middle { 0.85 } else { 0.40 } * gain),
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

/// A soft round light. A round rectangle is shaded pixel by pixel, where a
/// filled path would be drawn in visible bands.
fn glow(shape: Shape, at: [f32; 2], radius: f32, tint: Color, alpha: f32) -> Shape {
    // Bright at the heart, and still falling at the rim.
    let stops: [(f32, Color); 17] = std::array::from_fn(|i| {
        let t = i as f32 / 16.0;
        let left = 1.0 - t;
        (
            t,
            tint.alpha(alpha * (0.75 * left * left * left + 0.25 * left)),
        )
    });
    let [x, y] = at;
    shape.rounded_rect_gradient(
        [x - radius, y - radius, radius * 2.0, radius * 2.0],
        radius,
        Gradient::radial(at, radius, stops),
    )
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
        shape = glow(shape, node.at, radius, tint, alpha);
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
            .children(node.lines.iter().filter(|_| node.named).map(|words| {
                let color = if quiet_name { ink_soft() } else { ink() };
                line(words, color, NAME)
            }))
            .children(
                node.sub
                    .filter(|_| node.named)
                    .map(|sub| line(sub, sub_color, NOTE)),
            );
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
    let ideas = match lit {
        0 => {
            return "Nenhuma ideia acesa ainda. Uma acende quando você acerta sem ajuda."
                .to_owned();
        }
        1 => "1 ideia acesa".to_owned(),
        n => format!("{n} ideias acesas"),
    };
    match (hidden, lit - hidden) {
        (0, 1) => format!("{ideas}, acertada sem ajuda."),
        (0, _) => format!("{ideas}, todas acertadas sem ajuda."),
        (_, 1) => format!("{ideas}. Aqui aparece a mais recente."),
        (_, shown) => format!("{ideas}. Aqui aparecem as {shown} mais recentes."),
    }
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
        (Some(next), true) => format!("Quando quiser, você pode aprender: {next}."),
        (None, true) => "Quando quiser, você pode aprender uma ideia nova.".to_owned(),
        (None, false) => String::new(),
    };
    line.push_str(&more);
    (title, line.trim().to_owned())
}

/// A name short enough for a button or a mission.
fn short(name: &str) -> String {
    middle(name, 26)
}

/// Shorter words for a window too low to hold the full ones.
fn in_one_line(sky: &Sky, mission: Mission, name: String, about: String) -> (String, String) {
    match mission {
        Mission::NewIdea => (middle(&name, 34), about),
        Mission::Review => (name, "Sem IA".to_owned()),
        Mission::Challenge => (
            format!("Desafio: {} ideias seguidas", sky.challenge().len()),
            about,
        ),
    }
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
        // Focus can rest here, where Enter does nothing.
        .focusable(true)
        .tab_index(-1)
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
fn panel(s: &State, sky: &Sky, compact: bool) -> El {
    let missions = sky.missions();
    let picked = s.mission.min(missions.len() - 1);
    let options = missions.iter().enumerate().map(|(i, &mission)| {
        let (mut name, mut about) = mission_words(sky, mission, s.minutes);
        let spoken = format!("{name}. {about}");
        if compact {
            (name, about) = in_one_line(sky, mission, name, about);
        }
        let on = i == picked;
        let e = option()
            .py(if compact { 9.0 } else { 13.0 })
            .key(format!("mission-{i}"))
            .role("radio")
            .checked(on)
            .label(spoken)
            .child(text(&*name).font(LABEL).color(ink()).w_full().wrap())
            .child(text(&*about).font(SMALL).color(ink_soft()).w_full().wrap())
            .on_press(press(move |s| s.mission = i));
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
    .on_press(press_and_wait(move |s| s.ask(ask.clone())));
    let question = if compact {
        TextStyle::new(15.0, 600.0).lh(21.0)
    } else {
        TextStyle::new(19.0, 600.0).lh(26.0)
    };
    col()
        .gap(if compact { 6.0 } else { 9.0 })
        .child(
            text("O que você quer fazer hoje?")
                .font(question)
                .color(ink())
                .w_full()
                .wrap()
                .role("heading")
                .pb(if compact { 0.0 } else { 4.0 }),
        )
        .children(options)
        .child(
            col()
                .w_full()
                .pt(if compact { 2.0 } else { 6.0 })
                .child(begin),
        )
        .children(s.waiting_for_lesson().then(|| {
            row()
                .justify_center()
                .child(quiet("Cancelar").key("give-up").on_press(press_give_up))
        }))
}

/// What happened today, and the two ways on.
fn summary(s: &State, sky: &Sky, narrow: bool) -> El {
    let (title, line) = ending(sky);
    let stop = primary("Parar por hoje", true)
        .key("leave")
        .on_press(press(State::leave));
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
            .on_press(press(move |s| s.ask(ask.clone())))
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
    page.child(ways.pt(8.0))
}

/// The sky of a topic, or with `end` the close of a session.
pub fn page(s: &State, sky: &Sky, end: bool, look: Look, window: f32) -> El {
    let narrow = window < WIDE_MIN;
    // Too low for everything: the way to begin has to stay on screen.
    let compact = narrow && look.short;
    let layout = if narrow {
        column(sky, end, (window - 28.0).min(600.0))
    } else {
        wide(sky, end)
    };
    let drawing = constellation(&layout, end, &s.twinkle, s.backdrop.clock());
    let name = heading(&format!("Seu céu de {}", inside_a_sentence(&sky.topic)));
    let count = sentence(&count_line(sky.stars.len(), layout.hidden));
    let sheet = |inside: El, key: &'static str| {
        look.glass(col(), 30.0)
            .key(key)
            .padding(match (compact, look.narrow) {
                (true, _) => 14.0,
                (false, true) => 20.0,
                (false, false) => 24.0,
            })
            .shrink_by(0.0)
            .child(inside)
    };
    let width = layout.width;
    match (end, narrow) {
        (false, false) => {
            let title = col().gap(4.0).child(name).child(count).w(520.0);
            let title = placed(title, 40.0, 18.0, &layout);
            let side = sheet(panel(s, sky, false), "sheet").w(318.0);
            let side = placed(side, 634.0, 112.0, &layout);
            drawing.child(title).child(side)
        }
        // Narrow: what can be done comes first, so it is reached first.
        (false, true) if compact => col()
            .w(width)
            .gap(8.0)
            .child(name)
            .child(sheet(panel(s, sky, true), "sheet").w_full())
            .child(count)
            .child(drawing),
        (false, true) => col()
            .w(width)
            .gap(16.0)
            .child(col().gap(4.0).child(name).child(count))
            .child(sheet(panel(s, sky, false), "sheet").w_full())
            .child(drawing),
        (true, false) => col()
            .w(width)
            .items_center()
            .gap(12.0)
            .child(drawing)
            .child(sheet(summary(s, sky, false), "sheet").w(600.0)),
        // Narrow: what happened comes first, so the way out is on screen.
        (true, true) => col()
            .w(width)
            .gap(16.0)
            .child(sheet(summary(s, sky, true), "sheet").w_full())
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
            if !a.named {
                continue;
            }
            let [x, y, w, h] = a.label;
            assert!(
                x >= 0.0 && y >= 0.0 && x + w <= layout.width && y + h <= layout.height,
                "{what}: {:?} leaves the sky",
                a.label
            );
            for b in layout.nodes[i + 1..].iter().filter(|b| b.named) {
                assert!(!overlap(a.label, b.label), "{what}: names overlap");
                assert!(a.at != b.at, "{what}: stars overlap");
            }
        }
        for link in &layout.links {
            for step in 0..=60 {
                let [x, y] = curve(link, 0.0, step as f32 / 60.0);
                for node in layout.nodes.iter().filter(|n| n.named) {
                    let [lx, ly, w, h] = node.label;
                    // Only the middle of a name's box holds its letters.
                    let inner = [lx + 4.0, ly + 3.0, w - 8.0, h - 6.0];
                    assert!(
                        !overlap(inner, [x, y, 0.5, 0.5]),
                        "{what}: a thread crosses {} at {:?}, {link:?}",
                        node.name,
                        node.label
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
    fn threads_neither_cross_nor_run_through_a_star() {
        for lit in 0..=40 {
            for end in [false, true] {
                let sky = sky(lit, true);
                for layout in [wide(&sky, end), column(&sky, end, 392.0)] {
                    for (i, link) in layout.links.iter().enumerate() {
                        for other in &layout.links[i + 1..] {
                            assert!(!cross(link, other), "{lit}, end {end}: {link:?} {other:?}");
                        }
                        for node in &layout.nodes {
                            if node.at == link.a || node.at == link.b {
                                continue;
                            }
                            for step in 0..=60 {
                                let [x, y] = curve(link, 0.0, step as f32 / 60.0);
                                let gap = (x - node.at[0]).hypot(y - node.at[1]);
                                assert!(
                                    gap >= 12.0,
                                    "{lit}, end {end}: through {:?} at {:?}, {link:?}",
                                    node.star,
                                    node.at
                                );
                            }
                        }
                    }
                    let dotted = layout.links.iter().filter(|l| l.dotted).count();
                    assert_eq!(dotted, usize::from(lit > 0), "{lit}");
                    for link in layout.links.iter().filter(|l| !l.dotted) {
                        for node in layout.nodes.iter().filter(|n| n.named) {
                            let [x, y, w, h] = node.label;
                            for step in 0..=60 {
                                let [px, py] = curve(link, 0.0, step as f32 / 60.0);
                                assert!(
                                    !overlap(
                                        [x + 4.0, y + 3.0, w - 8.0, h - 6.0],
                                        [px, py, 0.5, 0.5]
                                    ),
                                    "{lit}: through the name of {}",
                                    node.name
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn every_lit_star_is_joined_to_the_others() {
        for lit in 1..=40 {
            for next in [true, false] {
                for end in [false, true] {
                    let sky = sky(lit, next);
                    for layout in [wide(&sky, end), column(&sky, end, 392.0)] {
                        let group = groups(&layout.nodes, &layout.links);
                        let lit_groups: Vec<usize> = (0..layout.nodes.len())
                            .filter(|&i| layout.nodes[i].star.is_some())
                            .map(|i| group[i])
                            .collect();
                        assert!(
                            lit_groups.iter().all(|g| *g == lit_groups[0]),
                            "{lit} lit, next {next}, end {end}: {lit_groups:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn only_the_newest_names_stay_at_the_end() {
        let mut seven = sky(7, true);
        for (i, star) in seven.stars.iter_mut().enumerate() {
            star.fresh = i >= 5;
        }
        let named: Vec<Option<usize>> = wide(&seven, true)
            .nodes
            .iter()
            .filter(|n| n.named)
            .map(|n| n.star)
            .collect();
        assert_eq!(named, [Some(3), Some(4), Some(5), Some(6), None]);
        assert!(wide(&seven, false).nodes.iter().all(|n| n.named));
    }

    #[test]
    fn a_star_keeps_its_place_and_many_ideas_are_counted() {
        let at = |lit: usize, star: usize| {
            let layout = wide(&sky(lit, true), false);
            let found = layout.nodes.iter().find(|n| n.star == Some(star));
            found.map(|n| n.at)
        };
        for lit in 2..30 {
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
        assert!(long[1].ends_with("música") && long.iter().all(|l| l.chars().count() <= 15));
        assert_eq!(
            lines("Leitura de partitura número 23", 15),
            ["Leitura de", "part… número 23"]
        );
        assert_eq!(
            lines("Inconstitucionalissimamente", 15),
            ["Inconstit…mente"]
        );
    }

    #[test]
    fn the_end_is_true_and_kind_for_any_count() {
        let mut s = sky(0, true);
        s.next = Some("Acorde de Sol".into());
        assert_eq!(ending(&s).0, "Hoje você praticou");
        assert!(ending(&s).1.starts_with("Quando quiser"));
        s.practiced = false;
        assert_eq!(ending(&s).0, "Por hoje é isso");
        s = sky(1, false);
        assert_eq!(ending(&s).0, "Hoje você acendeu 1 ideia");
        s = sky(4, false);
        assert_eq!(ending(&s).0, "Hoje você acendeu 2 ideias");
        assert!(ending(&s).1.ends_with("as duas sem ajuda."));
        assert_eq!(count_line(1, 0), "1 ideia acesa, acertada sem ajuda.");
        assert_eq!(
            count_line(34, 23),
            "34 ideias acesas. Aqui aparecem as 11 mais recentes."
        );
        assert_eq!(inside_a_sentence("Violão"), "violão");
        assert_eq!(inside_a_sentence("SQL"), "SQL");
    }
}
