//! Colours, type and the glass itself.

use rune::tok::motion;
use rune::{BackdropBlur, Color, Cx, El, Shadow, TextStyle, auto_grow, col, text};

/// `0xrrggbb` in sRGB; `Color` holds linear light.
pub fn rgb(hex: u32) -> Color {
    let channel = |shift: u32| {
        let s = ((hex >> shift) & 0xff) as f32 / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    Color {
        r: channel(16),
        g: channel(8),
        b: channel(0),
        a: 1.0,
    }
}

pub fn ink() -> Color {
    rgb(0xf6f2ea)
}
pub fn ink_soft() -> Color {
    rgb(0xc9d0d0)
}
pub fn ink_faint() -> Color {
    rgb(0xbcc7c8)
}
pub fn thread() -> Color {
    rgb(0xffb58a)
}
pub fn night() -> Color {
    rgb(0x0e1a1f)
}

pub const BODY: TextStyle = TextStyle::new(17.0, 400.0).lh(27.0);
pub const LABEL: TextStyle = TextStyle::new(15.0, 550.0).lh(21.0);
pub const SMALL: TextStyle = TextStyle::new(13.0, 450.0).lh(19.0);
pub const TITLE: TextStyle = TextStyle::new(27.0, 600.0).lh(35.0).tracking(-0.4);

#[derive(Clone, Copy)]
pub struct Look {
    pub narrow: bool,
    /// Room for a visual beside the words.
    pub wide: bool,
    pub short: bool,
    clear: bool,
    blur: bool,
}

impl Look {
    pub fn new<S: 'static>(cx: &Cx<S>) -> Self {
        let clear = !cx.system_reduced_transparency();
        Self {
            narrow: cx.window_width() < 600.0,
            wide: cx.window_width() >= 900.0,
            short: cx.window_height() < 620.0,
            clear,
            blur: clear && cx.blur_allowed(),
        }
    }

    /// One sheet of frosted glass: a dark tint, a rim lit from above, a deep soft shadow.
    /// Without blur it turns nearly solid, so text stays readable.
    pub fn glass(self, e: El, radius: f32) -> El {
        let tint = if self.blur {
            0.40
        } else if self.clear {
            0.88
        } else {
            1.0
        };
        let e = e
            .radius(radius)
            .fill(night().alpha(tint))
            .border_gradient(1.0, Color::WHITE.alpha(0.52), Color::WHITE.alpha(0.10))
            .box_shadow(Shadow {
                x: 0.0,
                y: 28.0,
                blur: 64.0,
                spread: -20.0,
                color: Color {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.48,
                },
                inset: false,
            });
        if self.blur {
            // Light caught inside the upper edge gives the sheet its thickness.
            e.box_shadow(Shadow {
                x: 0.0,
                y: 10.0,
                blur: 22.0,
                spread: -8.0,
                color: Color::WHITE.alpha(0.16),
                inset: true,
            })
            .backdrop_blur(BackdropBlur::new(20.0).saturate(1.6))
        } else {
            e
        }
    }
}

fn control(label: &str, style: TextStyle) -> El {
    text(label)
        .font(style)
        .label(label)
        .shrink_by(0.0)
        .press_scale(0.97)
        .motion(motion::SNAPPY)
        .role("button")
        .focusable(true)
        // Tab reaches the page first; help and the top bar say otherwise.
        .tab_index(1)
}

/// The one thing to do next. `ready` false keeps its place but steps back.
pub fn primary(label: &str, ready: bool) -> El {
    let e = control(label, LABEL).px(24.0).py(12.0).radius(22.5);
    if ready {
        e.color(night()).fill(ink()).hover_fill(Color::WHITE)
    } else {
        e.color(ink_faint())
            .fill(Color::WHITE.alpha(0.07))
            .disabled(true)
    }
}

/// A secondary choice: only its words until pointed at.
pub fn quiet(label: &str) -> El {
    control(label, SMALL)
        .color(ink_soft())
        .px(13.0)
        .py(8.0)
        .radius(17.5)
        .fill(Color::WHITE.alpha(0.0))
        .hover_fill(Color::WHITE.alpha(0.11))
}

/// A full-width row to pick from.
pub fn option() -> El {
    col()
        .w_full()
        .px(18.0)
        .py(13.0)
        .gap(2.0)
        .radius(16.0)
        .fill(Color::WHITE.alpha(0.07))
        .hover_fill(Color::WHITE.alpha(0.14))
        .border(1.0, Color::WHITE.alpha(0.09))
        .press_scale(0.985)
        .motion(motion::SNAPPY)
        .role("button")
        .focusable(true)
        .tab_index(1)
}

/// A text box that grows with what is in it, then scrolls inside its rim.
pub fn area(input: El, focused: bool) -> El {
    let input = input
        .tab_index(1)
        .w_full()
        .px(18.0)
        .py(14.0)
        .color(ink())
        .caret(thread(), thread().alpha(0.30));
    col()
        .w_full()
        .shrink_by(0.0)
        .radius(16.0)
        .fill(Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.26,
        })
        .border(
            1.0,
            if focused {
                thread().alpha(0.85)
            } else {
                Color::WHITE.alpha(0.16)
            },
        )
        .motion(motion::SNAPPY)
        .child(auto_grow(input, 5, 9))
}

pub fn field(input: El, focused: bool) -> El {
    input
        .tab_index(1)
        .w_full()
        .px(18.0)
        .py(14.0)
        .radius(16.0)
        .color(ink())
        .caret(thread(), thread().alpha(0.30))
        .fill(Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.26,
        })
        .border(
            1.0,
            if focused {
                thread().alpha(0.85)
            } else {
                Color::WHITE.alpha(0.16)
            },
        )
        .motion(motion::SNAPPY)
}
