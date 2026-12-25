# Architecture (2026-12-23)

Goal: a learning companion for any subject, designed for any adult (18+).
A person who knows nothing about AI installs it, signs in with Google, and learns.

- Targets: Windows 10+ x64 and Linux x64 (main). Phone: a separate Gemini Skill, no shared state (Gems were removed on 2026-12-17).
- UI: native Rust with Rune (`ui/`), pinned revision. No webview.
- Logic: `core/` (plain Rust, no UI dependency). `core/src/tutor.rs` turns each `Ask` from the window into one `Reply`:
  it checks every agent turn against the step format, asks for one correction, and stores attempts and review dates.
  Stopping and reviewing do not need the agent.
- `ui/src/engine.rs` runs the tutor on its own thread; the window sends an `Ask` and is woken by the `Reply`.
  Progress lives in `%LOCALAPPDATA%\Fio\fio.db` (Linux: `$XDG_DATA_HOME/fio` or `~/.local/share/fio`).
- `Brake` (`core/src/tutor.rs`) ends a waiting request from the window: stop, cancel sign-in, cancel a start, quit. After quit, queued requests are not served. A choice is recorded before the agent is asked, so stopping keeps it; free text needs the agent's verdict and is lost if stopped before it.
  The replacement request releases it, and replies carry a number so late ones are dropped.
- Linux: Rune loads Vulkan, Wayland or X11, xkbcommon, fontconfig and FreeType at run time, so `ldd` does not
  show them; `packaging/linux/build.sh` lists them by hand. Without a GPU, Mesa's lavapipe draws. The installed
  command is `fio-tutor` (Debian's `fio` is a disk benchmark). CI (`.github/workflows/ci.yml`) opens the window
  under X11 only; Wayland is untested.
- On Unix the Antigravity install runs Google's script with `curl` or `wget`; `agy` is looked for on `PATH`
  and in `~/.local/bin`, since desktop launchers may not have it on `PATH`.
- Without an account the window offers a scripted example lesson (`ui/src/demo.rs`). `FIO_DEMO=1` forces it.
- Sign-in uses a separate ACP client that does not own its descendants, so closing it does not close the browser.
- Engine: the UNMODIFIED official Antigravity CLI, run as `agy acp` over stdio.
  Google FAQ permits a third-party UI over ACP. It forbids using its OAuth tokens outside the runtime.
  Therefore: never read, copy or store Google credentials. Sign-in only through ACP `authenticate`.
- The tutor needs no computer tools: every ACP permission request is denied, the cwd is an empty app folder,
  never pass --dangerously-skip-permissions.
- The app, not the model, owns memory: progress, mastery and review dates are in local SQLite.
- Own material (`core/src/material.rs`): cleaned, cut at a paragraph to 40,000 characters, and sent as one JSON
  string in a `material` event, with `material_rules.md`, in the first prompt of each conversation. It is data:
  the string cannot be closed from inside, and permissions stay denied whatever it says. One text per topic in the
  `materials` table, created on open without a schema version bump so 0.1.2 can still open the database.
- Adapt from observed performance, never from a diagnosis label. No telemetry.
- Teaching rules: `docs/ENSINO.md`.
- Development uses the mock agent only; `ui` tests build it from `core/`. No real sign-in or lesson has been run yet.
  Never spend the owner's Antigravity quota.

## Visuals
- The AI attaches a JSON `visual` to a step: data, never code or markup. Six types: plot, bars, steps, map, table, scene;
  plot, bars and scene take sliders and readouts.
- `core/src/visual.rs` validates and bounds it, `core/src/tutor.rs` carries it, `ui/src/visual.rs` draws it natively.
- Formulas are evaluated locally by a small arithmetic evaluator, so moving a slider uses no quota.
- A bad visual is dropped and the step is still shown; the reason goes with the next event as `visual_not_shown`.
- Inspired by the idea of [open-intelligent-ui](https://github.com/thesysdev/open-intelligent-ui) (MIT); none of its code is used.

## Runs on weak PCs (user requirement)
- Glass and animated backdrop are on by default; without blur or transparency the sheet becomes nearly solid.
  The backdrop stops when unfocused, hidden, paused or under reduced motion.
- Rune documents a CPU fallback without a GPU. Not verified here with our shader.
- `agy` itself measured 124 MB RAM idle and 333 MB on disk (1.6.3, Windows): start it on demand, stop it when idle.
- Reviews of saved items must work with `agy` closed. RAM of our own app is not measured yet.
