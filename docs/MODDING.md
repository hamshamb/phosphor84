# Modding

Mods add colour themes, songs and rule variants. A mod is plain JSON: it cannot run code,
read files or reach the network. Mods are read once when the game starts, so restart the
game after adding or changing one.

## Where mods go

The game reads two `mods` folders:

- next to `phosphor84.exe`
- inside the data folder: `%LOCALAPPDATA%\PHOSPHOR84\mods`, or `data\mods` in portable
  mode

Put each mod in its own folder as `mod.json`, or drop a single `.json` file straight into a
`mods` folder. The **Mods** screen on the main menu lists every mod it found and what each
one added. Press **O** there to open the data folder's `mods` folder.

If a mod has a mistake, the whole mod is skipped and the Mods screen shows the reason, for
example `SKIPPED: TURBO: DAS DELAY MUST BE FROM 1 TO 60`. Unknown fields are reported too,
so a misspelt setting never fails silently. Other mods still load.

The release includes `mods\example-pack\mod.json`, which uses every kind of content and is
a good starting point.

## File layout

```json
{
  "name": "My Pack",
  "author": "Your name",
  "description": "Optional, for people reading the file.",
  "version": "1.0",
  "themes": [],
  "songs": [],
  "variants": []
}
```

Only `name` is required. Names are shown in capitals and may use letters, digits, spaces
and `. , : ; ! ? ' - + / ( ) & % #`. A mod file can be up to 256 KB, with up to 32 themes,
32 songs and 32 variants.

## Themes

A theme maps the brightness of every colour a cabinet draws onto your own colours, darkest
first. Themes appear after the built-in ones under **Settings > Display > Theme** and on
every setup screen.

```json
{
  "name": "Sunset",
  "colors": ["#1a0f2e", "#5c2a6e", "#c8485a", "#f09a5a", "#ffe0a8"],
  "smooth": false,
  "strength": 1.0
}
```

| Field | Meaning |
| --- | --- |
| `colors` | 2 to 16 colours as `#rrggbb`, darkest first |
| `smooth` | `false` snaps to the nearest colour, like a limited palette. `true` blends between them |
| `strength` | 0 to 1. Below 1 mixes the original colours back in |

The game remembers a mod theme by name. If the mod is removed, the original theme is used.

## Songs

Songs use the same note notation as the built-in soundtrack and play through the
cabinet's sound chip filter. They are added to the **Music** choice on the setup screen of
the cabinets you list.

```json
{
  "name": "First Light",
  "tempo": 8,
  "cabinets": ["cartridge", "super", "pocket-color"],
  "parts": [
    { "instrument": "pulse_lead", "pan": -0.2, "score": "E5:2 G5:2 A5:4 | G5:2 E5:2 D5:4" },
    { "instrument": "triangle_bass", "score": "[ A2:2 A3:2 ]x2 [ F2:2 F3:2 ]x2" },
    { "instrument": "drums", "score": "k:2 h:2 s:2 h:2" }
  ]
}
```

| Field | Meaning |
| --- | --- |
| `tempo` | rows per second, 1 to 30 |
| `cabinets` | cabinet names; leave out for every cabinet with music. The terminal cabinet has no music |
| `parts` | 1 to 6 voices, each with an `instrument`, a `score` and an optional `pan` from -1 (left) to 1 (right) |

Score notation:

| Token | Meaning |
| --- | --- |
| `C4`, `F#5`, `Bb3` | a note for one row |
| `:n` after a token | lasts `n` rows, 1 to 256, as in `A4:4` |
| `.` | rest |
| `-` | hold the previous note one more row (`-:3` for three) |
| `k`, `s`, `h` | kick, snare and hat, for the `drums` instrument |
| `[ ... ]xN` | repeat the group N times, 1 to 64 |
| `\|` | bar line, ignored |

Each part loops on its own, so a two-bar drum loop under an eight-bar melody is fine.
Keep part lengths dividing evenly into the longest one to keep them in step.

Instruments: `soft_lead`, `arp`, `triangle_bass`, `drums`, `speaker`, `fm_lead`,
`fm_bass`, `pad`, `arcade_lead`, `saw_bass`, `pulse_lead`, `pulse_harmony`,
`pocket_lead`, `pocket_wave`, `bell`, `saw_pad`.

## Rule variants

A variant copies a cabinet's rules, changes the fields you set and appears as an extra mode
on that cabinet's setup screen, marked `(MOD)`. Its look, board size and clock stay those of
the base cabinet. Every variant keeps its own leaderboard, so mod scores never mix with the
built-in modes.

```json
{
  "name": "Turbo",
  "base": "cartridge",
  "description": "Faster from the first piece.",
  "gravity": [30, 26, 22, 18, 15, 12, 10, 8, 6, 5, 4, 3, 2, 1],
  "das": [12, 4],
  "line_points": [50, 150, 400, 1500]
}
```

Cabinet names for `base` (and for song `cabinets`): `phosphor`, `micro`, `pixel`, `coinop`,
`cartridge`, `pocket`, `super`, `pocketcolor`. Dashes, spaces and the year are optional, so
`coin-op` and `cartridge89` also work.

Every other field is optional. Timings are in frames of the base cabinet's clock.

| Field | Values | Meaning |
| --- | --- | --- |
| `description` | text | shown on the setup screen, up to 32 characters |
| `gravity` | 1 to 100 numbers, each 1 to 255 | frames per row by level; later levels use the last number |
| `das` | `[delay, repeat]`, 1 to 60 and 1 to 30 | auto shift timing |
| `lock_delay` | 0 to 120 | 0 locks on contact; otherwise frames a grounded piece waits |
| `lock_resets` | 0 to 30 | moves or turns that restart the lock delay |
| `soft_drop` | 0 to 10 | frames per row while Down is held; 0 removes soft drop |
| `hard_drop` | `true` or `false` | the drop key |
| `kicks` | `true` or `false` | blocked turns try one cell to each side |
| `turn` | `"both"` or `"one"` | turn directions |
| `randomizer` | `"uniform"`, `"reroll"`, `"no_triple"`, `"bitwise"`, `"history"` | how pieces are picked |
| `preview` | `true` or `false` | whether the next piece starts shown |
| `entry_delay` | 0 to 60 | frames before the next piece appears |
| `line_clear` | 0 to 120 | frames the line clear animation holds play |
| `max_start` | 0 to 29 | highest selectable starting level |
| `max_level` | 1 to 99 | highest level reached |
| `lines_per_level` | 1 to 100 | lines per level up |
| `line_points` | four numbers, 0 to 100000 | points for 1 to 4 lines, times (level + 1); replaces the cabinet's scoring |
| `drop_points` | 0 to 10 | points per row dropped, with `line_points`; default 1 |
| `goal` | `"endless"`, `{ "lines": 40 }`, `{ "seconds": 120 }` | when the game ends |
| `ranking` | `"score"` or `"time"` | `time` needs a lines goal |

Without `line_points` the variant keeps its cabinet's scoring formula.
