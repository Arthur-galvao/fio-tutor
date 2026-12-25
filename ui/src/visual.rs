//! Draws what the teacher attached to a screen. The numbers come from formulas
//! that run here, so moving a control answers at once and asks the AI nothing.

use rune::tok::motion;
use rune::{
    Color, Drag, El, GridTrack, LineCap, Phase, Shape as Ink, StrokeStyle, TextStyle, Tx,
    canvas_with, col, el, row, text,
};
use tutor_core::visual::{
    Art, Bars, Control, Line, Map, Mark, Plot, Shape, Stage, Table, Tone, Visual,
};

use crate::look::{LABEL, SMALL, ink, ink_faint, ink_soft, night, rgb, thread};
use crate::state::State;

const TINY: TextStyle = TextStyle::new(12.0, 500.0).lh(16.0);
const FIGURE: TextStyle = TextStyle::new(22.0, 600.0).lh(28.0).tracking(-0.3);
const KNOB: f32 = 20.0;
const NODE_H: f32 = 48.0;
/// Points along a curve; enough to look smooth at this width.
const SAMPLES: usize = 160;

fn cool() -> Color {
    rgb(0x8ed6cf)
}

fn tone(tone: Tone) -> Color {
    match tone {
        Tone::Ink => ink(),
        Tone::Soft => ink_soft().alpha(0.7),
        Tone::Accent => thread(),
        Tone::Cool => cool(),
    }
}

/// Told apart by dashes too, not by colour alone.
fn line_look(i: usize) -> (Color, StrokeStyle) {
    match i {
        0 => (thread(), StrokeStyle::new()),
        1 => (cool(), StrokeStyle::new().with_dash_array([8.0, 7.0])),
        _ => (ink(), StrokeStyle::new().with_dash_array([1.0, 6.0])),
    }
}

pub fn visual(
    v: &Visual,
    values: &[f64],
    picked: Option<usize>,
    narrow: bool,
    compact: bool,
) -> El {
    let art = match &v.art {
        Art::Plot(p) => plot(p, v, values, if compact { 112.0 } else { 200.0 }),
        Art::Bars(b) => bars(b, v, values),
        Art::Steps(stages) => steps(stages, picked),
        Art::Map(m) => map(m, picked, narrow, compact),
        Art::Table(t) => table(t),
        Art::Scene(marks) => scene(marks, &v.caption, values),
    };
    let mut card = col()
        .key("visual")
        .w_full()
        .gap(14.0)
        .padding(if narrow { 14.0 } else { 18.0 })
        .radius(18.0)
        .fill(Color::BLACK.alpha(0.20))
        .border(1.0, Color::WHITE.alpha(0.08))
        .child(art);
    if !v.readouts.is_empty() {
        card = card.child(
            row()
                .w_full()
                .flex_wrap()
                .gap(22.0)
                .children(v.readouts.iter().map(|r| {
                    let shown = r
                        .value
                        .at(values)
                        .map_or_else(|| "sem valor".into(), |n| amount(n, &r.unit));
                    col()
                        .child(text(&*r.label).font(TINY).color(ink_faint()))
                        .child(text(shown).font(FIGURE).color(ink()))
                })),
        );
    }
    card.children(v.controls.iter().enumerate().map(|(i, control)| {
        let value = values.get(i).copied().unwrap_or(control.start);
        slider(i, control, value)
    }))
    .child(
        text(&*v.caption)
            .font(SMALL)
            .color(ink_soft())
            .w_full()
            .wrap(),
    )
}

// ---- numbers ----

/// Brazilian notation, and no more digits than the size calls for.
fn number(n: f64) -> String {
    let size = n.abs();
    if size >= 1e9 || (size > 0.0 && size < 0.005) {
        return format!("{n:.2e}").replace('.', ",");
    }
    let digits = if size >= 1000.0 { 0 } else { 2 };
    let fixed = format!("{size:.digits$}");
    let (whole, part) = fixed.split_once('.').unwrap_or((&fixed, ""));
    let part = part.trim_end_matches('0');
    let mut out = grouped(whole);
    if !part.is_empty() {
        out.push(',');
        out.push_str(part);
    }
    if n < 0.0 && out != "0" {
        out.insert(0, '−');
    }
    out
}

fn grouped(whole: &str) -> String {
    let mut out = String::new();
    for (i, digit) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(digit);
    }
    out
}

fn amount(n: f64, unit: &str) -> String {
    match unit {
        "" => number(n),
        "R$" | "$" | "US$" | "€" if n.abs() < 1e9 => {
            let fixed = format!("{:.2}", n.abs());
            let (whole, cents) = fixed.split_once('.').unwrap_or((&fixed, "00"));
            let sign = if n < 0.0 && fixed != "0.00" {
                "−"
            } else {
                ""
            };
            format!("{sign}{unit} {},{cents}", grouped(whole))
        }
        "%" | "°" => format!("{}{unit}", number(n)),
        _ => format!("{} {unit}", number(n)),
    }
}

// ---- controls ----

/// The closest value the control allows.
pub fn snapped(control: &Control, value: f64) -> f64 {
    let steps = ((value - control.min) / control.step).round();
    let grid = (control.min + steps * control.step).clamp(control.min, control.max);
    // The top may sit between two steps and still has to be reachable.
    if (control.max - value).abs() <= (value - grid).abs() {
        control.max
    } else {
        grid
    }
}

/// `by` steps up or down the grid, also from a top that is off it.
fn stepped(control: &Control, value: f64, by: f64) -> f64 {
    let at = (value - control.min) / control.step;
    let from = if by > 0.0 {
        (at + 1e-6).floor()
    } else {
        (at - 1e-6).ceil()
    };
    snapped(control, control.min + (from + by) * control.step)
}

fn slider(i: usize, control: &Control, value: f64) -> El {
    let (min, max, step) = (control.min, control.max, control.step);
    let part = ((value - min) / (max - min)).clamp(0.0, 1.0) as f32;
    let shown = amount(value, &control.unit);
    let bar = |fill: Color| {
        el().h(4.0)
            .radius(2.0)
            .fill(fill)
            .a11y_hidden()
            .shrink_by(1.0)
            .min_w(0.0)
    };
    let grid = control.clone();
    let track = row()
        .key(format!("control-{i}"))
        .role("slider")
        .label(control.label.clone())
        .a11y_value(shown.clone())
        .range_value(value, min, max)
        .range_step(step)
        .focusable(true)
        .tab_index(1)
        .w_full()
        .h(32.0)
        .center_y()
        .radius(16.0)
        .cursor(rune::Cursor::Pointer)
        // Shares above 1 always fill the whole track.
        .child(bar(thread().alpha(0.9)).grow(part * 100.0))
        .child(
            el().size(KNOB, KNOB)
                .shrink_by(0.0)
                .radius(KNOB / 2.0)
                .fill(ink())
                .a11y_hidden(),
        )
        .child(bar(Color::WHITE.alpha(0.18)).grow((1.0 - part) * 100.0))
        .on_drag(move |s: &mut State, d: &mut Drag, _: &mut Tx| {
            if d.phase == Phase::Down {
                d.data = part;
            }
            let along = if d.cancelled() {
                d.data
            } else {
                ((d.x - KNOB / 2.0) / (d.w - KNOB).max(1.0)).clamp(0.0, 1.0)
            };
            s.turn_control(i, min + f64::from(along) * (max - min));
        })
        .on_step(move |s: &mut State, by, _: &mut Tx| {
            s.turn_control(i, stepped(&grid, value, f64::from(by)));
        })
        .on_step_limit(move |s: &mut State, end, _: &mut Tx| {
            s.turn_control(i, if end { max } else { min });
        })
        .on_set_value(move |s: &mut State, to, _: &mut Tx| s.turn_control(i, to));
    col()
        .w_full()
        .child(
            row()
                .w_full()
                .center_y()
                .child(text(&*control.label).font(SMALL).color(ink_soft()))
                .child(el().grow(1.0))
                .child(text(shown).font(LABEL).color(ink())),
        )
        .child(track)
}

/// Where the controls can take a value: now, and with each control at either
/// end. Scales are fixed over all of it, so what moves is the curve, not the axis.
fn reach(v: &Visual, values: &[f64]) -> Vec<Vec<f64>> {
    let mut all = vec![Vec::new()];
    for control in &v.controls {
        all = all
            .into_iter()
            .flat_map(|before: Vec<f64>| {
                [control.min, control.max].map(|end| {
                    let mut set = before.clone();
                    set.push(end);
                    set
                })
            })
            .collect();
    }
    all.push(values.to_vec());
    all.push(v.start_values());
    all
}

// ---- plot ----

/// Lowest and highest value to show. A curve that runs off to infinity is cut
/// where the rest of it can still be read.
fn span(mut seen: Vec<f64>) -> (f64, f64) {
    seen.sort_by(f64::total_cmp);
    let (Some(&first), Some(&last)) = (seen.first(), seen.last()) else {
        return (0.0, 1.0);
    };
    let at = |part: f64| seen[((seen.len() - 1) as f64 * part).round() as usize];
    let (low, high) = (at(0.05), at(0.95));
    let wide = (high - low) * 10.0;
    let mut min = if low - first > wide { low } else { first };
    let mut max = if last - high > wide { high } else { last };
    if min > 0.0 && min < max * 0.5 {
        min = 0.0;
    }
    if max < 0.0 && max > min * 0.5 {
        max = 0.0;
    }
    if max - min <= f64::EPSILON * max.abs().max(1.0) {
        // Adding 1 to 1e20 changes nothing, so the margin grows with the value.
        let margin = (max.abs() * 1e-3).max(1.0);
        (min - margin, max + margin)
    } else {
        (min, max)
    }
}

/// Round values inside the span, about three of them.
fn ticks(min: f64, max: f64) -> Vec<f64> {
    let rough = (max - min) / 3.0;
    let ten = 10_f64.powf(rough.log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|k| k * ten)
        .find(|step| *step >= rough)
        .unwrap_or(rough);
    let first = (min / step).ceil();
    (0..6)
        .map(|i| (first + f64::from(i)) * step)
        .take_while(|tick| *tick <= max + step * 1e-6)
        .collect()
}

/// Whether the curve breaks between two samples instead of merely rising fast.
/// Halving the gap shrinks the rise of a continuous curve, never that of a jump.
fn jumps(
    y: &mut impl FnMut(f64) -> Option<f64>,
    mut a: (f64, f64),
    mut b: (f64, f64),
    tall: f64,
) -> bool {
    let rise = (b.1 - a.1).abs();
    let Some(middle) = y((a.0 + b.0) / 2.0) else {
        return true;
    };
    // A pole crossed from the same side can leave both samples level.
    if (middle - a.1.max(b.1)).max(a.1.min(b.1) - middle) > tall * 10.0 {
        return true;
    }
    // Small moves on one side of zero cannot mislead anyone.
    if rise == 0.0 || (rise <= tall * 0.05 && (a.1 < 0.0) == (b.1 < 0.0)) {
        return false;
    }
    for _ in 0..16 {
        let x = (a.0 + b.0) / 2.0;
        let Some(middle) = y(x) else {
            return true;
        };
        if (middle - a.1).abs() > (b.1 - middle).abs() {
            b = (x, middle);
        } else {
            a = (x, middle);
        }
    }
    (b.1 - a.1).abs() > rise * 0.5
}

/// The unbroken stretches of a curve, as (sample, value). A gap or a jump in
/// the formula is a gap in the line.
fn runs(
    mut y: impl FnMut(f64) -> Option<f64>,
    x_min: f64,
    x_max: f64,
    tall: f64,
) -> Vec<Vec<(usize, f64)>> {
    let mut all = Vec::new();
    let mut run: Vec<(usize, f64)> = Vec::new();
    let mut before: Option<(f64, f64)> = None;
    for i in 0..=SAMPLES {
        let x = x_min + (x_max - x_min) * i as f64 / SAMPLES as f64;
        let now = y(x).map(|value| (x, value));
        let joined = match (before, now) {
            (Some(a), Some(b)) => !jumps(&mut y, a, b, tall),
            _ => false,
        };
        if !joined {
            all.push(std::mem::take(&mut run));
        }
        if let Some((_, value)) = now {
            run.push((i, value));
        }
        before = now;
    }
    all.push(run);
    all.retain(|run| run.len() > 1);
    all
}

/// `y` of `x` for one line with the controls as they are.
fn curve<'a>(line: &'a Line, values: &[f64]) -> impl FnMut(f64) -> Option<f64> + use<'a> {
    let mut input = values.to_vec();
    input.push(0.0);
    move |x| {
        if let Some(last) = input.last_mut() {
            *last = x;
        }
        line.y.at(&input)
    }
}

fn plot(p: &Plot, v: &Visual, values: &[f64], tall: f32) -> El {
    let seen = reach(v, values)
        .iter()
        .flat_map(|set| {
            p.lines.iter().flat_map(|line| {
                let y = curve(line, set);
                (0..=SAMPLES)
                    .map(|i| p.x_min + (p.x_max - p.x_min) * i as f64 / SAMPLES as f64)
                    .filter_map(y)
                    .collect::<Vec<_>>()
            })
        })
        .collect();
    let (low, high) = span(seen);
    let height = move |y: f64| (1.0 - (y - low) / (high - low)) as f32;
    let marks = ticks(low, high);

    let grid: Vec<f32> = marks.iter().map(|y| height(*y)).collect();
    let strokes: Vec<(usize, Vec<[f32; 2]>)> = p
        .lines
        .iter()
        .enumerate()
        .flat_map(|(i, line)| {
            runs(curve(line, values), p.x_min, p.x_max, high - low)
                .into_iter()
                .map(move |run| {
                    let points = run.into_iter().map(|(at, y)| {
                        // Far outside is as good as just outside, and draws safely.
                        [at as f32 / SAMPLES as f32, height(y).clamp(-1.0, 2.0)]
                    });
                    (i, points.collect())
                })
        })
        .collect();
    let drawing = canvas_with(move |[w, h], _| {
        let mut shape = Ink::new();
        for y in &grid {
            let y = y * h;
            shape = shape.line(
                [0.0, y],
                [w, y],
                1.0,
                LineCap::Butt,
                Color::WHITE.alpha(0.12),
            );
        }
        for (i, points) in &strokes {
            let (color, style) = line_look(*i);
            let points: Vec<[f32; 2]> = points.iter().map(|[x, y]| [x * w, y * h]).collect();
            shape = shape.stroke_styled(points, false, 2.5, style, color);
        }
        shape
    })
    .label(v.caption.clone())
    .w_full()
    .h(tall)
    .clip_rounded(4.0);

    let faint = |words: String| text(words).font(TINY).color(ink_faint());
    let legend = row()
        .w_full()
        .flex_wrap()
        .gap(16.0)
        .children((!p.y_label.is_empty()).then(|| faint(p.y_label.clone())))
        .children(p.lines.iter().enumerate().map(|(i, line)| {
            row()
                .center_y()
                .gap(7.0)
                .child(
                    canvas_with(move |[w, h], _| {
                        let (color, style) = line_look(i);
                        Ink::new().stroke_styled(
                            [[1.0, h / 2.0], [w - 1.0, h / 2.0]],
                            false,
                            2.5,
                            style,
                            color,
                        )
                    })
                    .size(24.0, 10.0)
                    .shrink_by(0.0)
                    .a11y_hidden(),
                )
                .child(text(&*line.label).font(TINY).color(ink_soft()))
        }));
    col()
        .w_full()
        .gap(8.0)
        .child(legend)
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    // The scale stands beside the drawing, each value at its line.
                    el().w(56.0).h(tall).shrink_by(0.0).children(
                        marks
                            .iter()
                            .map(|y| faint(number(*y)).absolute(0.0, height(*y) * tall - 8.0)),
                    ),
                )
                .child(el().grow(1.0).min_w(0.0).child(drawing)),
        )
        .child(
            row()
                .w_full()
                .center_y()
                .child(el().w(64.0).shrink_by(0.0))
                .child(faint(number(p.x_min)))
                .child(el().grow(1.0))
                .child(faint(p.x_label.clone()))
                .child(el().grow(1.0))
                .child(faint(number(p.x_max))),
        )
}

// ---- bars ----

fn bars(b: &Bars, v: &Visual, values: &[f64]) -> El {
    let top = reach(v, values)
        .iter()
        .flat_map(|set| b.bars.iter().filter_map(|bar| bar.value.at(set)))
        .fold(0.0_f64, |top, n| top.max(n.abs()));
    col()
        .w_full()
        .gap(12.0)
        .children(b.bars.iter().enumerate().map(|(i, bar)| {
            let value = bar.value.at(values);
            let part = value.map_or(0.0, |n| {
                if top > 0.0 {
                    (n.abs() / top).min(1.0) as f32
                } else {
                    0.0
                }
            });
            let below = value.is_some_and(|n| n < 0.0);
            let shown = value.map_or_else(|| "sem valor".into(), |n| amount(n, &b.unit));
            let share = |share: f32| el().h(10.0).radius(5.0).min_w(0.0).grow(share * 100.0);
            col()
                .key(format!("bar-{i}"))
                .w_full()
                .gap(5.0)
                .child(
                    row()
                        .w_full()
                        .gap(12.0)
                        .child(
                            text(&*bar.label)
                                .font(SMALL)
                                .color(ink_soft())
                                .grow(1.0)
                                .wrap(),
                        )
                        .child(text(shown).font(LABEL).color(ink()).shrink_by(0.0)),
                )
                .child(
                    row()
                        .w_full()
                        .radius(5.0)
                        .fill(Color::WHITE.alpha(0.08))
                        .child(
                            share(part)
                                .fill(if below { cool() } else { thread() })
                                .motion(motion::SNAPPY),
                        )
                        .child(share(1.0 - part)),
                )
        }))
}

// ---- steps ----

/// One stage open at a time: the order stays in view, the reading stays short.
fn steps(stages: &[Stage], picked: Option<usize>) -> El {
    let last = stages.len().saturating_sub(1);
    col()
        .w_full()
        .children(stages.iter().enumerate().map(|(i, stage)| {
            let open = picked == Some(i);
            let knot = el()
                .size(12.0, 12.0)
                .shrink_by(0.0)
                .radius(6.0)
                .border(1.5, thread().alpha(0.9))
                .fill(thread().alpha(if open { 1.0 } else { 0.0 }));
            let string =
                el().w(2.0)
                    .grow(1.0)
                    .fill(thread().alpha(if i == last { 0.0 } else { 0.35 }));
            let mut words = col().grow(1.0).min_w(0.0).pb(14.0).gap(3.0).child(
                text(format!("{}. {}", i + 1, stage.label))
                    .font(LABEL)
                    .color(if open { ink() } else { ink_soft() })
                    .w_full()
                    .wrap(),
            );
            if open && !stage.text.is_empty() {
                words = words.child(
                    text(&*stage.text)
                        .font(SMALL)
                        .color(ink_soft())
                        .w_full()
                        .wrap(),
                );
            }
            row()
                .key(format!("stage-{i}"))
                .role("button")
                .label(if open && !stage.text.is_empty() {
                    format!("{}. {}", stage.label, stage.text)
                } else {
                    stage.label.clone()
                })
                .expanded(open)
                .focusable(true)
                .tab_index(1)
                .w_full()
                .gap(13.0)
                .radius(8.0)
                .child(
                    col()
                        .items_center()
                        .pt(4.0)
                        .gap(4.0)
                        .child(knot)
                        .child(string),
                )
                .child(words)
                .on_press(move |s: &mut State| s.pick(i))
        }))
}

// ---- map ----

/// Where each idea sits, as parts of the drawing. Causes above, effects below;
/// a closed cycle goes around.
fn places(m: &Map) -> (Vec<[f32; 2]>, usize, usize) {
    let n = m.nodes.len();
    let mut level: Vec<Option<usize>> = (0..n)
        .map(|i| (!m.links.iter().any(|link| link.to == i)).then_some(0))
        .collect();
    if level.iter().all(Option::is_none) {
        let around = (0..n)
            .map(|i| {
                let turn = std::f32::consts::TAU * i as f32 / n as f32;
                [0.5 + 0.34 * turn.sin(), 0.5 - 0.41 * turn.cos()]
            })
            .collect();
        return (around, 3, n.clamp(3, 5));
    }
    for depth in 0..n {
        for link in &m.links {
            if level[link.from] == Some(depth) && level[link.to].is_none() {
                level[link.to] = Some(depth + 1);
            }
        }
    }
    // A cycle nothing leads into goes last.
    let deepest = level.iter().flatten().max().copied().unwrap_or(0);
    let level: Vec<usize> = level
        .into_iter()
        .map(|at| at.unwrap_or(deepest + 1))
        .collect();
    let rows = level.iter().max().copied().unwrap_or(0) + 1;
    let size = |row: usize| level.iter().filter(|at| **at == row).count();
    let widest = (0..rows).map(size).max().unwrap_or(1);
    let spots = (0..n)
        .map(|i| {
            let before = level[..i].iter().filter(|at| **at == level[i]).count();
            [
                (before as f32 + 0.5) / size(level[i]) as f32,
                (level[i] as f32 + 0.5) / rows as f32,
            ]
        })
        .collect();
    (spots, widest, rows)
}

/// From one box to the other, stopping at their edges.
fn between(a: [f32; 2], b: [f32; 2], half: [f32; 2]) -> Option<([f32; 2], [f32; 2])> {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let part = (half[0] / dx.abs().max(1e-3)).min(half[1] / dy.abs().max(1e-3));
    (part < 0.48).then(|| {
        (
            [a[0] + dx * part, a[1] + dy * part],
            [b[0] - dx * part, b[1] - dy * part],
        )
    })
}

fn arrow(shape: Ink, a: [f32; 2], b: [f32; 2], width: f32, dashed: bool, color: Color) -> Ink {
    let shape = line(shape, a, b, width, dashed, color);
    let turn = (b[1] - a[1]).atan2(b[0] - a[0]);
    let wing = |side: f32| {
        let turn = turn + side;
        [b[0] - 8.0 * turn.cos(), b[1] - 8.0 * turn.sin()]
    };
    shape.stroke([wing(0.5), b, wing(-0.5)], width, color)
}

fn line(shape: Ink, a: [f32; 2], b: [f32; 2], width: f32, dashed: bool, color: Color) -> Ink {
    if dashed {
        let style = StrokeStyle::new().with_dash_array([5.0, 6.0]);
        shape.stroke_styled([a, b], false, width, style, color)
    } else {
        shape.line(a, b, width, LineCap::Round, color)
    }
}

/// Centres a child on a point given as parts of the parent.
fn centred(at: [f32; 2], child: El) -> El {
    row()
        .absolute_frac(at[0], at[1])
        .size(0.0, 0.0)
        .center_y()
        .justify_center()
        .child(child.shrink_by(0.0))
}

fn map(m: &Map, picked: Option<usize>, narrow: bool, compact: bool) -> El {
    let (spots, widest, rows) = places(m);
    let room = if narrow { 300.0 } else { 484.0 };
    let width = (room / widest as f32 - 14.0).min(150.0);
    // A mid-size window is short on height; a narrow one scrolls anyway.
    let pitch = if compact && !narrow { 84.0 } else { 94.0 };
    let height = rows as f32 * pitch - 24.0;

    let half = [width / 2.0 + 5.0, NODE_H / 2.0 + 5.0];
    let links: Vec<([f32; 2], [f32; 2], bool)> = m
        .links
        .iter()
        .map(|link| {
            let lit = picked.is_some_and(|at| at == link.from || at == link.to);
            (spots[link.from], spots[link.to], lit)
        })
        .collect();
    let threads = canvas_with(move |[w, h], _| {
        let mut shape = Ink::new();
        for (a, b, lit) in &links {
            let color = if *lit {
                thread()
            } else {
                Color::WHITE.alpha(0.42)
            };
            let ends = between([a[0] * w, a[1] * h], [b[0] * w, b[1] * h], half);
            if let Some((a, b)) = ends {
                shape = arrow(shape, a, b, 1.75, false, color);
            }
        }
        shape
    })
    .absolute(0.0, 0.0)
    .w_full()
    .h_full()
    .a11y_hidden();

    let names = m
        .links
        .iter()
        .filter(|link| !link.label.is_empty())
        .map(|link| {
            let (a, b) = (spots[link.from], spots[link.to]);
            centred(
                [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0],
                text(&*link.label)
                    .font(TINY)
                    .color(ink_soft())
                    .px(6.0)
                    .radius(8.0)
                    .fill(night().alpha(0.85)),
            )
        });
    let nodes = m.nodes.iter().enumerate().map(|(i, node)| {
        let on = picked == Some(i);
        let mut label = node.label.clone();
        for link in m.links.iter().filter(|link| link.from == i) {
            label.push_str(&format!(", {} {}", link.label, m.nodes[link.to].label));
        }
        centred(
            spots[i],
            row()
                .key(format!("node-{i}"))
                .role("button")
                .label(label)
                .expanded(on)
                .focusable(true)
                .tab_index(1)
                .size(width, NODE_H)
                .px(8.0)
                .center_y()
                .justify_center()
                .radius(14.0)
                .fill(if on {
                    thread().alpha(0.26)
                } else {
                    Color::WHITE.alpha(0.09)
                })
                .hover_fill(Color::WHITE.alpha(0.16))
                .border(
                    1.0,
                    if on {
                        thread()
                    } else {
                        Color::WHITE.alpha(0.16)
                    },
                )
                .motion(motion::SNAPPY)
                .child(
                    text(&*node.label)
                        .font(SMALL)
                        .color(ink())
                        .align(rune::Align::Center)
                        .w_full()
                        .min_w(0.0)
                        .wrap()
                        .max_lines(2),
                )
                .on_press(move |s: &mut State| s.pick(i)),
        )
    });
    let mut whole = col().w_full().gap(12.0).child(
        el().w_full()
            .h(height)
            .child(threads)
            .children(names)
            .children(nodes),
    );
    if m.nodes.iter().any(|node| !node.text.is_empty()) {
        let words = picked.and_then(|i| m.nodes.get(i)).map_or(
            "Toque em uma ideia para ver mais.",
            |node| {
                if node.text.is_empty() {
                    &node.label
                } else {
                    &node.text
                }
            },
        );
        whole = whole.child(text(words).font(SMALL).color(ink()).w_full().wrap());
    }
    whole
}

// ---- table ----

fn table(t: &Table) -> El {
    let columns = vec![GridTrack::new(0.0, 1.0); t.columns.len()];
    let line = |cells: &[String], head: bool| {
        el().w_full()
            .grid_columns(&columns)
            .gap(12.0)
            .py(9.0)
            .children(cells.iter().enumerate().map(|(i, cell)| {
                text(&**cell)
                    .font(if head || i == 0 { LABEL } else { SMALL })
                    .color(if head {
                        thread()
                    } else if i == 0 {
                        ink()
                    } else {
                        ink_soft()
                    })
                    .min_w(0.0)
                    .wrap()
            }))
    };
    col()
        .w_full()
        .child(line(&t.columns, true))
        .children(t.rows.iter().flat_map(|cells| {
            [
                el().w_full().h(1.0).fill(Color::WHITE.alpha(0.12)),
                line(cells, false),
            ]
        }))
}

// ---- scene ----

/// A mark with its formulas already worked out, in scene units.
enum Drawn {
    Line([f32; 2], [f32; 2], bool, bool),
    Circle([f32; 2], f32, bool),
    Rect([f32; 4], bool),
    Path(Vec<[f32; 2]>, bool, bool),
}

/// A mark whose formula has no value right now is left out.
fn drawn(shape: &Shape, values: &[f64]) -> Option<Drawn> {
    // Far outside the canvas nothing shows; the limit keeps the maths safe.
    let at = |e: &tutor_core::visual::Expr| e.at(values).map(|n| n.clamp(-1e4, 1e4) as f32);
    Some(match shape {
        Shape::Line {
            x1,
            y1,
            x2,
            y2,
            arrow,
            dashed,
        } => Drawn::Line([at(x1)?, at(y1)?], [at(x2)?, at(y2)?], *arrow, *dashed),
        Shape::Circle { x, y, r, filled } => {
            Drawn::Circle([at(x)?, at(y)?], at(r)?.max(0.0), *filled)
        }
        Shape::Rect { x, y, w, h, filled } => {
            Drawn::Rect([at(x)?, at(y)?, at(w)?.max(0.0), at(h)?.max(0.0)], *filled)
        }
        Shape::Path {
            points,
            closed,
            filled,
        } => Drawn::Path(
            points
                .iter()
                .map(|(x, y)| Some([at(x)?, at(y)?]))
                .collect::<Option<_>>()?,
            *closed,
            *filled,
        ),
        Shape::Text { .. } => return None,
    })
}

fn scene(marks: &[Mark], caption: &str, values: &[f64]) -> El {
    let shapes: Vec<(Color, Drawn)> = marks
        .iter()
        .filter_map(|mark| Some((tone(mark.tone), drawn(&mark.shape, values)?)))
        .collect();
    let drawing = canvas_with(move |[w, _], _| {
        let unit = w / 100.0;
        let to = |p: &[f32; 2]| [p[0] * unit, p[1] * unit];
        let mut shape = Ink::new();
        for (color, mark) in &shapes {
            let (points, closed, filled) = match mark {
                Drawn::Line(a, b, head, dashed) => {
                    let (a, b) = (to(a), to(b));
                    shape = if *head {
                        arrow(shape, a, b, 2.0, *dashed, *color)
                    } else {
                        line(shape, a, b, 2.0, *dashed, *color)
                    };
                    continue;
                }
                Drawn::Circle([x, y], r, filled) => {
                    let ring = (0..64)
                        .map(|i| {
                            let turn = std::f32::consts::TAU * i as f32 / 64.0;
                            to(&[x + r * turn.cos(), y + r * turn.sin()])
                        })
                        .collect();
                    (ring, true, *filled)
                }
                Drawn::Rect([x, y, w, h], filled) => (
                    vec![
                        to(&[*x, *y]),
                        to(&[x + w, *y]),
                        to(&[x + w, y + h]),
                        to(&[*x, y + h]),
                    ],
                    true,
                    *filled,
                ),
                Drawn::Path(points, closed, filled) => {
                    (points.iter().map(to).collect::<Vec<_>>(), *closed, *filled)
                }
            };
            if filled {
                shape = shape.fill(points.clone(), color.alpha(0.24));
            }
            shape = shape.stroke_styled(points, closed, 2.0, StrokeStyle::new(), *color);
        }
        shape
    })
    .label(caption)
    .w_full()
    .h_full();

    let words = marks.iter().filter_map(|mark| {
        let Shape::Text { x, y, text: words } = &mark.shape else {
            return None;
        };
        let spot = [
            (x.at(values)? / 100.0).clamp(-1.0, 2.0) as f32,
            (y.at(values)? / 60.0).clamp(-1.0, 2.0) as f32,
        ];
        Some(centred(
            spot,
            text(&**words).font(SMALL).color(tone(mark.tone)),
        ))
    });
    el().w_full()
        .aspect_fit(100.0 / 60.0)
        // The column has no height of its own to fit into.
        .max_h(300.0)
        .clip_rounded(10.0)
        .child(drawing)
        .children(words)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_read_as_in_brazil() {
        for (n, shown) in [
            (0.0, "0"),
            (3.5, "3,5"),
            (-0.25, "−0,25"),
            (999.999, "1.000"),
            (1234567.0, "1.234.567"),
            (0.1 + 0.2, "0,3"),
        ] {
            assert_eq!(number(n), shown);
        }
        assert_eq!(amount(1331.0, "R$"), "R$ 1.331,00");
        assert_eq!(amount(-2.5, "R$"), "−R$ 2,50");
        assert_eq!(amount(12.0, "%"), "12%");
        assert_eq!(amount(12.0, "kg"), "12 kg");
    }

    fn formula_line(y: &str) -> impl FnMut(f64) -> Option<f64> {
        let visual = tutor_core::visual::parse(&serde_json::json!({
            "type": "plot", "caption": "c", "x_min": -80, "x_max": 80,
            "lines": [{"label": "a", "y": y}]
        }))
        .unwrap();
        let Art::Plot(p) = visual.art else {
            panic!("not a plot")
        };
        move |x| p.lines[0].y.at(&[x])
    }

    #[test]
    fn a_curve_breaks_only_where_the_formula_jumps() {
        let count = |y: &str, tall: f64| runs(formula_line(y), -80.0, 80.0, tall).len();
        assert_eq!(count("1/(x-0.5)", 4.0), 2);
        assert_eq!(count("1/(x-0.3)", 8.0), 2);
        assert_eq!(count("floor(x/50)", 5.0), 4);
        for steep in [
            "x^3",
            "exp(x/8)",
            "(exp(4*x)-exp(-4*x))/(exp(4*x)+exp(-4*x))",
        ] {
            assert_eq!(count(steep, 2.0), 1, "{steep}");
        }
        assert_eq!(count("atan(50*x)", 3.0), 1);
        // Poles with the curve on the same side of both samples.
        assert_eq!(count("1/(x-0.5)^2", 4.0), 2);
        assert_eq!(count("1/(x-0.501)^2", 4.0), 2);
        // Smooth peaks and valleys halfway between two samples.
        for (smooth, tall) in [
            ("(x-0.5)^2", 6400.0),
            ("cos(x-0.5)", 2.0),
            ("exp(-50*(x-0.5)^2)", 2.0),
        ] {
            assert_eq!(count(smooth, tall), 1, "{smooth}");
        }
    }

    #[test]
    fn a_constant_huge_value_still_has_a_scale() {
        for n in [1e20, -1e20, 1e300] {
            let (low, high) = span(vec![n, n]);
            assert!(low < n && n < high, "{low} {high}");
        }
    }

    #[test]
    fn a_slider_reaches_both_ends_off_the_step_grid() {
        let c = Control {
            name: "k".into(),
            label: "K".into(),
            unit: String::new(),
            min: 0.0,
            max: 10.0,
            step: 3.0,
            start: 0.0,
        };
        assert_eq!(snapped(&c, 10.0), 10.0);
        assert_eq!(snapped(&c, 0.0), 0.0);
        assert_eq!(snapped(&c, 9.2), 9.0);
        assert_eq!(stepped(&c, 9.0, 1.0), 10.0);
        assert_eq!(stepped(&c, 10.0, -1.0), 9.0);
        assert_eq!(stepped(&c, 6.0, -1.0), 3.0);
    }

    #[test]
    fn a_scale_survives_what_a_formula_can_do() {
        assert_eq!(span(vec![]), (0.0, 1.0));
        assert_eq!(span(vec![5.0, 5.0]), (4.0, 6.0));
        assert_eq!(span(vec![1.0, 10.0]), (0.0, 10.0));
        let mut spike: Vec<f64> = (1..200).map(f64::from).collect();
        spike.push(1e9);
        assert!(
            span(spike).1 < 1000.0,
            "one spike does not flatten the rest"
        );
        for (low, high) in [(0.0, 1.0), (-3.0, 7.0), (1e-6, 2e-6), (-1e12, 1e12)] {
            let marks = ticks(low, high);
            assert!((1..=6).contains(&marks.len()), "{low} {high}: {marks:?}");
        }
    }
}
