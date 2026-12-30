# Cabinet rules

Every cabinet is a `Rules` value in `src/cabinets/`. The engine reads nothing else, so this
document and those files describe the same thing. Timings are in frames of the cabinet's
own clock. All wells are 10 columns wide with two hidden rows above the visible area.

The rules follow conventions documented for games of each era: turn systems, timer
rates, delayed auto shift, entry delays, gravity curves and scoring formulas. No code,
data or assets were taken from any existing game.

## Shared terms

- **Gravity**: frames per row at a given level.
- **DAS**: delayed auto shift. A held direction moves once, waits `delay` frames, then
  repeats every `repeat` frames. *Wall charge* means holding against a wall or stack keeps
  the charge full, so the next piece starts sliding at full speed.
- **Entry delay**: frames between a lock and the next piece appearing.
- **Contact lock**: a piece locks when gravity tries to move it down and cannot. It can
  still slide and turn until then.
- **Lock delay**: a grounded piece locks after a fixed number of frames. Some cabinets
  restart the timer when the piece moves or turns, up to a limit.
- **Line table**: 40 / 100 / 300 / 1200 points for 1 to 4 lines, times (level + 1).
- **Soft drop points**: one point per row of the soft drop that ended in the lock.

| | Phosphor | Micro | Pixel | Coin-Op | Cartridge | Pocket | Super | Pocket Color |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Clock | 50 Hz | 18.2065 Hz | 60 Hz | 60 Hz | 60.0988 Hz | 59.7275 Hz | 60.0988 Hz | 59.7275 Hz |
| Visible rows | 20 | 20 | 20 | 20 | 20 | 18 | 20 | 18 |
| Turns | one way | one way | both | one way | both | both | both | both |
| Kicks | none | none | none | 1 cell | none | none | none | 1 cell |
| DAS | 20 / 4 | 5 / 1 | 12 / 3 | 14 / 4 | 16 / 6, wall charge | 24 / 9 | 16 / 6 | 14 / 4 |
| Lock | contact | contact | contact | 30, no resets | contact | contact | contact | 30, 8 resets |
| Soft drop | none | none | 3 f/row | 1 f/row | 2 f/row | 3 f/row | 2 f/row | 1 f/row |
| Drop key | yes | yes | yes | no | no | no | no | yes |
| Preview | off, toggle | off, toggle | off, toggle | always | on, toggle | on, toggle | on, toggle | on, toggle |
| Entry delay | 1 | 1 | 6 | 15 | 10 to 18 | 2 | 12 | 8 |
| Line clear | 12 | 3 | 20 | 30 | 18 | 90 | 20 | 40 |
| Levels | 0 to 9 | 0 to 9 | 0 to 15 | 0 to 15 | 0 to 99 | 0 to 20 | 0 to 30 | 0 to 30 |
| Score cap | 999,999 | 999,999 | 999,999 | 9,999,999 | 999,999 | 999,999 | 9,999,999 | 9,999,999 |

On cabinets with one turn direction, both turn keys turn the piece anticlockwise.

## Phosphor '84

A text terminal. Blocks are drawn as `[]` in an 8 x 16 character cell grid at 640 x 400.

- Turn system: pieces turn inside a box aligned to its top row.
- Randomizer: uniform.
- Gravity by level: 40, 35, 30, 26, 22, 18, 14, 10, 7, 5.
- Level rises every 10 lines.
- Scoring: each piece pays level + 1, plus one point per row covered by the drop key.
  With the preview on, each payment is halved (minimum 1). Lines pay nothing directly.
- Sound: silent by default, as a terminal would be. *Terminal beeps* enables short tones
  for line clears, level ups, records and game over.

## Micro '86

An early PC with a 320 x 200 four-colour CGA picture and PC speaker sound.

- The game runs on the 18.2 Hz BIOS timer rate, so movement and gravity step coarsely.
- Gravity by level: 18, 16, 14, 12, 10, 8, 6, 4, 3, 2.
- Scoring: each piece pays 24 + 3 x level, less one point for every row it fell before
  the drop key was pressed. Dropping early pays most. With the preview on, a quarter is
  withheld.

## Pixel '88

A 16-colour EGA PC at 320 x 200, with four painted backdrops that rotate by level.

- Both turn directions, an unscored soft drop and a drop key.
- Endless mode can start on a cluttered well of 0, 2, 4, 6, 8 or 10 garbage rows.
- Gravity by level: 48, 42, 36, 30, 25, 20, 16, 12, 9, 7, 6, 5, 4, 3, 2, 2.
- Scoring: 21 + 3 x level + 2 x starting height, less the rows fallen before the drop
  key. With the preview on, a quarter is withheld.

## Coin-Op '89

An arcade cabinet at 320 x 240 with bevelled blocks and seven-segment counters.

- Turn system: pieces turn about the centre of their box. One turn button; if the turn is
  blocked, the piece tries one cell right, then one cell left.
- Randomizer: a piece that would be the third in a row is swapped for a different one.
- Lock delay: 30 frames, never reset by moving or turning. Falling a row resets it.
- Difficulty select: EASY, MEDIUM, HARD and EXPERT start at levels 0, 3, 6 and 9.
- Gravity by level: 40, 34, 29, 24, 20, 16, 13, 10, 8, 6, 5, 4, 3, 3, 2, 1.
- Scoring: lines pay 100 / 300 / 700 / 1500 x (level + 1); soft drop pays a point per row.
  Each round is 10 lines. Ending a round pays 50 x the new level for every empty row above
  the stack. Emptying the well pays 2000 x (level + 1).

## Cartridge '89

An 8-bit home console at 256 x 224 with a palette that changes every level.

- Turn system: pieces turn about a fixed pivot, right-handed. No kicks.
- Randomizer: picks from 8 slots; a repeat or the empty slot triggers one reroll from 7.
- DAS 16 / 6 with wall charge.
- Contact lock. Soft drop is 2 frames per row, must be held continuously to score, and
  must be pressed again for each new piece.
- Entry delay: 10 frames when the piece locks in the bottom two rows, plus 2 for every
  further 4 rows, up to 18.
- Starting level 0 to 19. The first level up comes after
  min(start x 10 + 10, max(100, start x 10 - 50)) lines, then every 10 lines.
- Gravity by level: 48, 43, 38, 33, 28, 23, 18, 13, 8, 6, 5, 5, 5, 4, 4, 4, 3, 3, 3,
  then 2 for levels 19 to 28 and 1 from level 29.
- Scoring: line table at the level the lines were cleared on, plus soft drop points.
- Modes: ENDLESS, and CLEAR 25 at a fixed level on a chosen garbage height.

## Pocket '89

A four-tone handheld at 160 x 144 with an 18-row well.

- Turn system: fixed pivot, left-handed. No kicks.
- Randomizer: up to three picks. A pick is rerolled while OR-ing its index into the
  indices of the previous two pieces sets no new bit, a cheap and imperfect repeat filter.
- DAS 24 / 9. Entry delay 2. Line clear 90 frames.
- Heart option: plays ten gravity levels faster.
- Gravity by level: 53, 49, 45, 41, 37, 33, 28, 22, 17, 11, 10, 9, 8, 7, 6, 6, 5, 5, 4, 4, 3.
- Scoring: line table plus soft drop points.
- Modes: ENDLESS and CLEAR 25.

## Super '94

A 16-bit console at 256 x 224 with parallax scenery, glossy blocks and an echoing
soundtrack.

- The Cartridge turn system, randomizer and gravity curve.
- Plain DAS 16 / 6, a held soft drop that carries over between pieces, a fixed entry delay
  of 12 and a level up every 10 lines from any start.
- Starting level 0 to 19, levels run to 30, seven-digit score.
- Scoring: line table plus soft drop points.
- Modes: ENDLESS and CLEAR 25.

## Pocket Color '98

A colour handheld at 160 x 144.

- Turn system: fixed pivot, left-handed, with one-cell kicks left then right.
- Randomizer: avoids the previous piece with up to two tries.
- Lock delay: 30 frames, restarted by up to 8 moves or turns while grounded.
- Soft drop 1 frame per row and a drop key, both scored a point per row.
- Gravity by level: 53, 49, 45, 41, 37, 33, 28, 22, 17, 11, 10, 9, 8, 7, 6, 6, 5, 5, 4, 4,
  3, 3, 3, 2, 2, 2, 2, 2, 1, 1, 1.
- Scoring: line table with the multiplier capped at level 20, plus soft and hard drop rows.
- Modes: MARATHON (endless), 3 MINUTE RUSH (score in 180 seconds) and 40 LINE SPRINT
  (ranked by time).

## Leaderboards

Each cabinet and mode has its own board, and Cartridge and Super endless games started at
level 10 or higher rank separately. Score boards rank by score, then lines. Sprint ranks
by time and only records completed runs. A game that ends with zero points is not
recorded.
