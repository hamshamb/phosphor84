# Architecture

PHOSPHOR '84 is one Rust crate: a library holding everything, and a small `main.rs` that
builds the window configuration and hands control to `app::run`.

```
src/
  engine/     rules-agnostic simulation, no graphics or audio
  cabinets/   one Rules value per cabinet
  render/     colour pipeline, bitmap font, CRT and LCD display, one skin per cabinet
  audio/      synthesizer, sequencer, songs, sound effects
  storage/    settings, high scores, file handling
  mods.rs     data-only mods: themes, songs, rule variants
  ui/         menu, library, setup, play, scores, settings, controls screens
  input.rs    keyboard and gamepad mapping
  app.rs      main loop, screen switching, demos, hotkeys
```

## Engine

`engine::game::Game` advances exactly one frame per `tick(Input)` call. It owns the board,
active piece, queue, score and phase (`Entry`, `Falling`, `Clearing`, `Over`, `Complete`)
and reports what happened through a list of `Event`s, which the UI turns into sound and
effects. The engine has no notion of time beyond frames and never reads the clock.

All behaviour that differs between cabinets comes from `engine::rules::Rules`: data fields
for dimensions, turn tables, kicks, DAS, lock, soft and hard drop, delays and modes, plus
four function pointers for gravity, entry delay, level progression and scoring. Scoring
receives a `LockInfo` describing the lock (lines, levels before and after, rows dropped,
stack state), so every formula in `docs/CABINETS.md` is a short pure function.

Turn tables (`engine::piece`) are built with `const fn` from base shapes: top-aligned box,
centred box, and right- or left-handed pivot. Randomizers live in `engine::random` and run
on a seeded xorshift generator, so a seed and an input sequence always replay the same
game. `engine::replay` records inputs as one `u16` per frame and is used by the tests.
`engine::bot` plays the attract-mode demos and watch mode through ordinary inputs. It only
plans placements it can reach (turn at spawn, slide along the row, drop), and looks one
piece ahead using the preview queue, examining the next piece for its six best first moves.
Its evaluation uses the usual board features (holes, row and column transitions, wells,
landing height). In build mode the right-hand column counts as a wall so an open well is
not penalised, one to three line clears cost points and four-line clears earn many; it
switches to survival when the stack passes 60% of the visible height or has holes, and back
only once the stack is under 35% with no holes. `Pace` sets ticks between taps and a short
think pause; the bot shortens both when the time before the piece lands is too short.
`tests/bot.rs` checks it survives and clears lines on every cabinet, and has an ignored
`report` test that prints per-cabinet statistics.

## Timing

`engine::timing::Clock` converts real elapsed nanoseconds into whole simulation frames for
the cabinet's rate, stored in micro-hertz. The accumulator is integer arithmetic, so there
is no drift, and long stalls are clamped to 100 ms. Rendering runs at the display rate and
never changes game speed.

Input is sampled every rendered frame into an `InputLatch`. Presses are kept until the next
simulation frame consumes them, so a tap shorter than one game frame still registers, which
matters on the 18.2 Hz Micro '86 clock.

## Rendering

Each cabinet skin draws its whole screen into an off-screen target at the cabinet's native
resolution (for example 256 x 224 or 160 x 144). `render::display::Display` scales that
target to the window by the largest whole number that fits, then applies the enabled
effects in Rust, with no shaders:

- curvature by drawing the frame on a 32 x 24 warped mesh, allocated once;
- scanlines, shadow mask, vignette and noise from small generated textures;
- glow from a half-resolution blurred copy;
- persistence and LCD ghosting by blending with the previous frame;
- colour bleed as an offset tinted draw;
- the LCD grid and tint for the handhelds.

Every colour passes through `render::ColorPipe`, which applies the theme, LCD tint and the
brightness, contrast and saturation grade. Generated textures are cached in `SkinCache`
and rebuilt only when the pipe changes. The font is an original 7 x 7 bitmap built into a
texture at startup.

## Audio

`audio::Audio` opens the default output device through `tinyaudio`. All synthesis happens
in the device callback: pulse, triangle, saw, sine, two-operator FM and noise voices with
envelopes and vibrato, a step sequencer for the songs, and a sound effect channel. Each
cabinet picks a profile that sets voices, filters and, for the 16-bit cabinet, an echo.
The main thread sends commands over a channel that the callback drains without blocking or
allocating. Songs are original and written in a compact note notation in `audio::music`.

## Storage

`storage::Storage` finds the data folder (portable folder if `portable.txt` sits next to
the executable, otherwise `%LOCALAPPDATA%\PHOSPHOR84`), loads JSON with serde defaults so
missing fields fall back cleanly, and saves through `write_atomic` (temporary file, then
rename). Unreadable files are renamed aside and replaced with defaults, and the player
sees a notice. Settings are saved shortly after a change and on exit.

## Mods

`mods::init` runs once at startup, before settings load, and scans the `mods` folders.
Each file is parsed with serde into strict structs that reject unknown fields, then checked
against limits and turned into engine data. A mod with any error is dropped whole and its
message kept for the Mods screen. Loaded content lives in a `OnceLock` for the rest of the
run.

- Themes become `Theme::Custom(index)` and map brightness onto a list of colours. The
  settings file stores them by name, and an unknown name falls back to the original theme.
- Songs are parsed with the same notation parser as the built-in soundtrack, now
  returning errors instead of panicking, and are appended after the built-in tracks.
  `audio::tracks_for` lists the songs a cabinet offers.
- Variants copy a cabinet's `Rules`, apply the overrides and are leaked once to get the
  `'static` lifetime the engine uses. Table overrides (gravity, line points, entry delay,
  lines per level) go in `Rules::tune`, which the engine consults through
  `Rules::gravity_at`, `points`, `entry_delay_at` and `level_at`. Built-in cabinets leave
  it empty. `mods::choices` returns a cabinet's modes followed by its variants, and the
  setup, play, library and score screens all go through it.

## Touch

`platform.rs` holds the few Windows calls the windowing library lacks. For touch it
subclasses the game window and handles `WM_POINTER` messages from touch and pen itself,
returning without calling the default procedure, so Windows never holds a tap back to
decide whether it is a gesture or turns it into a mouse click. It also switches off the
system's touch feedback visuals. Contacts are queued and drained once per frame.

`touch.rs` is plain logic with no drawing state, tested in `tests/touch.rs`. Each contact
is claimed by the control it lands on (pause, back, D-pad, nearest button, or pointer) and
keeps that role until it lifts. The D-pad is four-way with hysteresis on the sector
boundaries. The result is a `TouchPad` that `Controls::add_touch` merges into the gamepad
state, so the game, menus, pause and name entry need no touch-specific code; presses that
start and end between frames are still reported for one frame. Pointer contacts become a
`Mouse`: landing highlights, lifting clicks, dragging scrolls and holding right-clicks.

## UI

`app::App` holds all state and one view struct per screen. Each screen is an
`impl App` block in `ui/` with an update and a draw function. Menus are drawn at
640 x 360 in the same pipeline as the cabinets, so CRT effects and themes apply to them
too. The library and main menu run live bot demos of each cabinet.

## Tests

`tests/engine.rs` covers spawning, turning, kicks, collision, line clears, every scoring
formula, gravity timing, level progression, DAS and wall charge, lock delay, entry and
clear delays, modes, garbage, randomizers, seeded replays and clock drift. `tests/storage.rs`
covers settings and score round trips, corrupt and partial files, atomic writes,
leaderboard ordering and limits, and category separation. Unit tests check the font,
themes and song data.
