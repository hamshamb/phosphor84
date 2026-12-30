# PHOSPHOR '84

Eight falling-block cabinets in one native Windows program. Each cabinet is an original
game styled after a different machine from 1984 to 1998, with its own rules, timing,
scoring, pixel art and synthesized sound.

| Cabinet | Era | Character |
| --- | --- | --- |
| Phosphor '84 | Monochrome terminal | Text-mode well, one turn direction, placement scoring, silent unless beeps are enabled |
| Micro '86 | Early DOS PC | 18.2 Hz timer, CGA colours, PC speaker tunes, drop early for points |
| Pixel '88 | 16-colour PC | Painted EGA backdrops, both turn directions, bonus for a cluttered start |
| Coin-Op '89 | Arcade cabinet | Wall kicks, short lock delay, round bonuses, FM-style soundtrack |
| Cartridge '89 | 8-bit console | Restrictive turns, wall-charged auto shift, 40/100/300/1200 x (level + 1) |
| Pocket '89 | 4-tone handheld | 18-row LCD well, long line clear, heart option |
| Super '94 | 16-bit console | Parallax scenes, glossy blocks, echoing soundtrack |
| Pocket Color '98 | Colour handheld | Kicks, lock delay with resets, hard drop, Marathon, 3 Minute Rush, 40 Line Sprint |

Modern assists only appear where they suit the cabinet. There is no hold piece and no
ghost piece anywhere. Full rules are in [docs/CABINETS.md](docs/CABINETS.md).

## Running

Run `phosphor84.exe`. It needs no installer, no runtime and no network connection. Any
64-bit Windows 10 or 11 machine with OpenGL 2.1 or newer graphics will do.

Settings and high scores live in `%LOCALAPPDATA%\PHOSPHOR84`. To keep them next to the
executable instead, create an empty `portable.txt` beside it or turn on
**Settings > Storage > Portable mode**. Data then goes to a `data` folder next to the game.

## Controls

| Key | Action |
| --- | --- |
| Left, Right | Move |
| Down | Soft drop, or drop on cabinets without a soft drop |
| Up, X | Turn clockwise |
| Z | Turn anticlockwise |
| Space | Drop, where the cabinet has one |
| P, Esc | Pause |
| R | Restart (asks first) |
| Enter | Confirm |
| Tab | Next page in menus |
| F11 | Fullscreen |
| F5 / F6 | CRT effects / scanlines |
| F7 / F8 | Music / sound effects |
| F9 | Game size: fill, large, medium, small |
| M | Mute |
| F3 | Performance overlay |

Every game key can be rebound under **Controls**, with two keys per action. Gamepads work
without setup: d-pad or left stick to move and soft drop, A to turn clockwise, B or X to
turn anticlockwise, Y to drop, Start to pause and Back to restart. A and B can be swapped
in **Settings > Controls**.

Cabinets with one turn direction accept either turn key.

### Touch screens

Touch the screen and an on-screen gamepad appears during play: a D-pad in the bottom left,
A (turn clockwise) and B (turn anticlockwise) in the bottom right, DROP above them on
cabinets with a hard drop, and pause in the top right. It hides again when you use a key,
the mouse or a gamepad. Several fingers work at once, so you can hold a direction and turn
at the same time.

Buttons act the moment a finger lands. A finger belongs to the control it first touched
until it lifts, so a thumb that drifts off the D-pad keeps steering and rolling from B onto
A works without lifting. The D-pad's sideways zones are wider than down, so moving a piece
rarely soft drops it by accident.

In menus, tap to choose, drag to scroll and press and hold to step a setting backwards. A
BACK button replaces Esc. **Settings > Controls** sets when the gamepad shows (auto,
always or off), its size, its opacity and which side the D-pad is on.

The game reads touches straight from Windows instead of waiting for Windows to turn them
into mouse clicks, and switches off the system's touch ripples and press-and-hold ring. In
testing that brought a tap from about 79 ms to about 25 ms on a 60 Hz screen, most of which
is the time Windows itself takes to deliver the touch.

## Display

The picture is drawn at each cabinet's native resolution and scaled by whole numbers, so
pixels stay square and sharp. The picture stays centred in the window, and **Game size**
(or F9 during play) chooses how much of the window it fills: fill, large (the default),
medium or small. CRT curvature, scanlines, phosphor glow, shadow mask,
vignette, colour bleed, persistence, noise and signal wobble can each be switched on and
tuned, or picked as a preset. The handheld cabinets have their own LCD grid, ghosting,
tint and backlight options. None of these effects touch the game simulation.

Themes recolour a cabinet without changing its rules. Accessibility options cover high
contrast, reduced motion, no flashing, no CRT flicker, large menu text, per-piece
patterns and on-screen captions for important sounds.

## Watch mode

**Watch** on the main menu, or **W** on a cabinet in the library, lets the bot play endless
games while you watch. While the stack is low it builds flat, keeps the right-hand column
open and saves it for four-line clears; when the stack gets high it switches to survival.
When a game ends the next one starts on its own.

| Key | Action |
| --- | --- |
| Left / Right | Previous / next cabinet |
| Up / Down | Faster / slower: slow, normal, fast or max |
| C | Move to the next cabinet after each game |
| Esc | Back to the menu |

On a touch screen, tap the left or right half of the picture to change cabinet and drag
up or down to change speed. The controls line hides after a few seconds and comes back on
any input. Watched games never count for high scores. The bot speeds up on its own when
gravity gets too fast for the chosen speed, so slow and normal stay readable without the
bot losing every game early.

## Mods

Mods add colour themes, songs and rule variants written as plain JSON. They cannot run
code. Put them in a `mods` folder next to the game or in the data folder, then check the
**Mods** screen on the main menu. Variants get their own leaderboards, so mod scores never
mix with the built-in modes. The release ships an example pack in `mods\example-pack`,
and the format is in [docs/MODDING.md](docs/MODDING.md).

## High scores

Each cabinet and mode keeps its own top 20. Endless games started at level 10 or higher
rank separately on cabinets that allow such starts. Scores can be exported as JSON or
reset per cabinet or entirely from the **High Scores** screen. Saves are written to a
temporary file and renamed into place. An unreadable file is set aside as
`<name>.corrupt-<time>` and the game starts with defaults.

## Performance

Game logic and sound synthesis cost well under a millisecond per frame. While the window
is minimized the game keeps its music and timers running but stops drawing. With vsync off
and no frame limit the game draws as fast as the graphics card allows, so set a frame
limit under **Settings > Display** if that is not what you want.

## Building

Requires Rust 1.88 or newer with the MSVC toolchain.

```
cargo build --release
```

The executable is `target\release\phosphor84.exe`. It links the C runtime statically and
carries its icon and version information. Checks:

```
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

## Known limitations

- Audio uses the default output device chosen at startup. Switching devices while the
  game runs needs a restart. Without any audio device the game runs silently.
- Changing vsync takes effect on the next launch.
- Mods are read at startup. Restart after adding or editing one.
- Touch support was tested with Windows' touch injection, which produces the same messages
  as a touch screen, rather than on touch hardware. Touch controls are Windows only.
- Gamepad buttons use a fixed layout apart from the A/B swap. Only keyboard keys can be
  rebound.
- Windows is the only supported platform.

## Licence

MIT, see [LICENSE](LICENSE). Third-party crate licences are listed in
[THIRD_PARTY_NOTICES.txt](THIRD_PARTY_NOTICES.txt).

Author: hamshamb
