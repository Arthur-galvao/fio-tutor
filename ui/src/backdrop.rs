//! Luminous threads drifting behind the glass, drawn by one fragment shader.
//!
//! They flow on the entry screens and while the tutor is thinking, and glide to
//! rest while there is something to read. At rest no timer is armed and nothing
//! is redrawn. They bend under the pointer, and a glint runs along them each time
//! the lesson moves on. They never move unfocused, hidden, paused or with reduced motion.

use std::cell::Cell;
use std::sync::LazyLock;
use std::time::Duration;

use rune::{El, ElementShader, Live, ShaderSpec, Tx, WakeKey, el};

use crate::look::rgb;

const STEP: f64 = 1.0 / 30.0;
const WAKE: WakeKey = WakeKey::new(0x6669_6f01);
/// How long the glint of [`Backdrop::pulse`] takes to cross, in seconds.
const PULSE: f32 = 1.5;
/// How quickly the flow gathers and loses speed, per second.
const EASE: f64 = 1.3;
/// How long the threads keep their speed on a closing screen. Slowing down
/// takes about three and a half seconds more.
const LINGER: f64 = 2.5;

pub struct Backdrop {
    pub paused: bool,
    /// Set by the view from the system preference.
    pub reduced: Cell<bool>,
    pub focused: bool,
    /// The sky is on screen: the threads step back so the stars read.
    pub calm: bool,
    speed: f64,
    last: Option<f64>,
    closing_since: Option<f64>,
    phase: Live<f32>,
    dim: Live<f32>,
    /// 0 to 1 while the glint crosses; 1 is off.
    glint: Live<f32>,
    pointer: Live<[f32; 2]>,
}

impl Default for Backdrop {
    fn default() -> Self {
        Self {
            paused: false,
            reduced: Cell::new(false),
            // Focus events only report changes, so a new window starts focused.
            focused: true,
            calm: false,
            speed: 0.0,
            last: None,
            closing_since: None,
            phase: Live::new(4.0),
            dim: Live::new(0.0),
            glint: Live::new(1.0),
            pointer: Live::new([-9999.0, -9999.0]),
        }
    }
}

impl Backdrop {
    fn still(&self) -> bool {
        self.paused || self.reduced.get() || !self.focused
    }

    /// Whether a closing screen that has been up since `closing` became true
    /// should still flow.
    pub fn linger(&mut self, closing: bool, now: f64) -> bool {
        if !closing {
            self.closing_since = None;
            return false;
        }
        now - *self.closing_since.get_or_insert(now) < LINGER
    }

    /// Sends one glint along the threads.
    pub fn pulse(&mut self) {
        if !self.still() {
            self.glint.set(0.0);
        }
    }

    /// The threads give way under the pointer, in window points.
    pub fn follow(&mut self, x: f32, y: f32) {
        if !self.still() {
            self.pointer.set([x, y]);
        }
    }

    /// Advances to `now`. Returns whether another step is needed.
    fn step(&mut self, now: f64, flowing: bool, reading: bool) -> bool {
        let dim = match (self.calm, reading) {
            (true, _) => 2.0,
            (false, true) => 1.0,
            (false, false) => 0.0,
        };
        if self.still() {
            (self.speed, self.last) = (0.0, None);
            self.glint.set(1.0);
            self.dim.set(dim);
            return false;
        }
        let dt = self.last.map_or(STEP, |last| (now - last).clamp(0.0, 0.1));
        self.last = Some(now);
        let ease = 1.0 - (-EASE * dt).exp();
        let target = if flowing { 1.0 } else { 0.0 };
        self.speed += (target - self.speed) * ease;
        self.phase.set(self.phase.get() + (self.speed * dt) as f32);
        self.glint
            .set((self.glint.get() + dt as f32 / PULSE).min(1.0));
        let gap = dim - self.dim.get();
        self.dim.set(if gap.abs() < 0.004 {
            dim
        } else {
            self.dim.get() + gap * ease as f32
        });
        if !flowing && self.speed < 0.01 && self.glint.get() >= 1.0 && self.dim.get() == dim {
            (self.speed, self.last) = (0.0, None);
            return false;
        }
        true
    }

    /// Seconds of movement so far; it stands still whenever the threads do.
    pub fn clock(&self) -> Live<f32> {
        self.phase.clone()
    }

    /// Call from the app's `poll`. Returns whether anything moved.
    pub fn tick(&mut self, now: f64, flowing: bool, reading: bool, tx: &mut Tx) -> bool {
        let moving = tx.window_visible() && self.step(now, flowing, reading);
        if moving {
            tx.wake_after_key(WAKE, Duration::from_secs_f64(STEP));
        } else {
            tx.cancel_wake(WAKE);
        }
        moving
    }

    pub fn layer(&self) -> El {
        el().key("backdrop")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(rgb(0x0b161b))
            .shader(
                ElementShader::new(&*SPEC)
                    .live_f32(&self.phase)
                    .live_f32(&self.dim)
                    .live_f32(&self.glint)
                    .live_vec2(&self.pointer),
            )
    }
}

static SPEC: LazyLock<ShaderSpec> = LazyLock::new(|| ShaderSpec::new(WGSL));

const WGSL: &str = r#"
fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(12.9898, 78.233))) * 43758.5453);
}

// Height of bundle `k` at `x`, both in units of the window height.
fn flow(x: f32, k: f32, t: f32) -> f32 {
    return 0.20 * sin(x * 1.55 + t * 0.21 + k * 2.1)
        + 0.10 * sin(x * 2.9 - t * 0.16 + k * 4.7)
        + 0.035 * sin(x * 6.1 + t * 0.27 + k);
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let size = u_rune.size;
    // Values arrive packed: phase, dim, glint, pointer.x | pointer.y.
    let t = u_rune.params[0].x;
    // 0 entry screens, 1 reading, 2 the sky.
    let dim = min(u_rune.params[0].y, 1.0);
    let calm = clamp(u_rune.params[0].y - 1.0, 0.0, 1.0);
    let p = in.uv * size / size.y;
    let px = 1.0 / size.y;
    let glint_at = u_rune.params[0].z;
    let hand = vec2<f32>(u_rune.params[0].w, u_rune.params[1].x) / size.y;
    // The crossing light: a soft front with a longer tail, fading in and out.
    let front = p.x - (glint_at * 1.35 - 0.15) * size.x / size.y;
    let crossing = exp(-front * front * select(140.0, 14.0, front < 0.0)) * (1.0 - smoothstep(0.8, 1.0, glint_at));
    // Threads part around the pointer, strongest beside it and nothing far away.
    let away = p - hand;
    let near = exp(-dot(away, away) * 26.0);
    let q = vec2<f32>(p.x, p.y - 0.055 * near * clamp(away.y * 14.0, -1.0, 1.0));

    var c = mix(vec3<f32>(0.045, 0.092, 0.115), vec3<f32>(0.030, 0.050, 0.070), in.uv.y);

    var hues = array<vec3<f32>, 3>(
        vec3<f32>(0.98, 0.62, 0.40),
        vec3<f32>(0.32, 0.80, 0.75),
        vec3<f32>(0.90, 0.40, 0.48),
    );
    for (var b = 0; b < 3; b++) {
        let k = f32(b);
        let mid = 0.26 + 0.25 * k + flow(p.x, k, t);
        // The bundle pinches and opens like a twisted skein.
        let twist = sin(p.x * 1.9 + t * 0.19 + k * 1.7);
        let spread = 0.020 + 0.075 * abs(twist);
        let d = q.y - mid;
        // Soft light around the bundle: this is what the glass picks up.
        let halo = exp(-(d * d) / (2.0 * (spread + 0.045) * (spread + 0.045)));
        c += hues[b] * halo * (0.17 + 0.10 * near + 0.16 * crossing) * mix(1.0, 0.65, calm);
        if (abs(d) < spread * 1.3 + 0.02) {
            for (var i = 0; i < 9; i++) {
                let f = f32(i) / 8.0 * 2.0 - 1.0;
                // A soft turn: a hard sign() left a vertical seam where the strands cross.
                let turn = 2.0 * smoothstep(-0.08, 0.08, twist) - 1.0;
                let y = mid + spread * f * turn + 0.006 * sin(p.x * 9.0 + f * 5.0 + t * 0.4);
                let line = 1.0 - smoothstep(0.35 * px, 1.7 * px, abs(q.y - y));
                let glint = 0.45 + 0.55 * sin(p.x * 3.2 + f * 2.6 - t * 0.55 + k * 2.0);
                c += mix(hues[b], vec3<f32>(1.0, 0.95, 0.88), 0.25) * line * mix(1.0, 0.15, calm) * (max(glint, 0.08) * 0.52 + 0.25 * near + 0.75 * crossing);
            }
        }
    }
    c *= mix(1.0, 0.74, dim * (1.0 - calm));
    // Calm behind the header words.
    c *= mix(0.38, 1.0, smoothstep(0.05, 0.17, in.uv.y));
    // Under one step of noise: no banding in the dark gradients.
    c += (hash(in.pos.xy) - 0.5) / 255.0;
    return rune_from_srgb(vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0));
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    fn run(b: &mut Backdrop, from: f64, flowing: bool) -> Option<usize> {
        (0..600).find(|n| !b.step(from + *n as f64 * STEP, flowing, !flowing))
    }

    #[test]
    fn it_flows_until_there_is_something_to_read_then_rests() {
        let mut b = Backdrop {
            focused: true,
            ..Backdrop::default()
        };
        assert_eq!(run(&mut b, 0.0, true), None, "keeps flowing");
        let steps = run(&mut b, 20.0, false).expect("comes to rest");
        assert!(steps > 20, "it glides to a stop instead of freezing");
        let rest = b.phase.get();
        assert!(!b.step(60.0, false, true));
        assert_eq!(b.phase.get(), rest);
    }

    #[test]
    fn a_glint_crosses_once_even_while_reading() {
        let mut b = Backdrop {
            focused: true,
            ..Backdrop::default()
        };
        b.pulse();
        assert!(b.step(0.0, false, true));
        assert!(b.glint.get() < 1.0);
        assert!(run(&mut b, 0.1, false).is_some(), "it ends");
        assert_eq!(b.glint.get(), 1.0);
        b.paused = true;
        b.pulse();
        assert_eq!(b.glint.get(), 1.0, "paused means paused");
    }

    #[test]
    fn it_never_moves_unfocused_paused_or_with_reduced_motion() {
        let mut unfocused = Backdrop {
            focused: false,
            ..Backdrop::default()
        };
        assert!(!unfocused.step(1.0, true, false));
        let mut paused = Backdrop {
            focused: true,
            paused: true,
            ..Backdrop::default()
        };
        assert!(!paused.step(1.0, true, false));
        let mut reduced = Backdrop {
            focused: true,
            ..Backdrop::default()
        };
        reduced.reduced.set(true);
        assert!(!reduced.step(1.0, true, false));
        assert_eq!(reduced.phase.get(), Backdrop::default().phase.get());
    }
}
