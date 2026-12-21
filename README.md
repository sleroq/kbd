# Split keyboard layouts

[Requirements for future layouts](REQUIREMENTS.md) · [OP36 shortcuts](#op36-shortcuts) · [K:03 shortcuts](#k03-shortcuts)

| Board | Configurator | Typing layout | Other export |
| --- | --- | --- | --- |
| 42-key split (model unconfirmed) | Vial | [Untitled.vil](vial-42/Untitled.vil) | [Earlier variant](vial-42/default-new.vil) |
| Ergohaven OP36 (RMK/Rynk) | [Entropy](https://github.com/ergohaven/entropy) | [Typing.entlayout](op36/Typing.entlayout) | [Before customization](op36/Before.entlayout) |
| Ergohaven K:03 v3/v4 (Vial) | [Entropy](https://github.com/ergohaven/entropy) | [Typing.entlayout](k03/Typing.entlayout) | [Before customization](k03/Before.entlayout) |

Back up the connected keyboard first. Load only a matching board's file.
In Entropy, choose **\<board\> → Import layout** and include settings. To undo
the customization, import **Before.entlayout** with settings. The earlier Vial
variant is a separate layout, not a factory backup.

## OP36 shortcuts

Thumb keys from left to right, as seen from above:

    Num    Cmd    Space    |    Enter    Shift    Backspace

**Why these keys?** Mac first. Prefer layers over timed holds.

- **Plain letters** — no home-row modifier lag.
- **Direct Enter, Space, Backspace** — immediate typing, repeat and modified deletion.
- **Left Cmd + X/C/V/Z** — familiar one-handed edits. Cmd doubles as Linux Super.
- **Left Num, right Shift** — type digits with the mouse hand free.
- **Hold `/` + letter** — Right Cmd activates on the next keypress or after 200 ms, whichever comes first.
- **Tap `/` or hold Shift first and tap `/`** — release `/` before the next key to type `/` or `?`. Restore plain `/` for repeat.

### Hold Num (left outer thumb)

| Press | Result |
| --- | --- |
| Q W E R T | 1 2 3 4 5 |
| A S D F G | 6 7 8 9 0 |
| H J K L | Left, Down, Up, Right |
| N M comma | Home, Escape, End |
| U I | Page Down, Page Up |
| X / C | Option / Ctrl |
| V / B | Tab / left Shift |
| Tab (right of L) / period | Ctrl + Tab / Ctrl + Shift + Tab |
| O / P | Cmd (Super) / semicolon |
| Z or slash | Hold for Symbols |
| Y | Hold for Fn |

- **Num + X + H/L** — move by word (Option + arrow). Add Shift to select.
- **Num + X/C + Backspace** — Option/Ctrl + Backspace. Hold to repeat.
- **Cmd + Tab** — hold Cmd and tap the key right of L. On Num, use **Num + O + V**.
- **Ctrl + O** — hold Num + C, release Num, tap O. Keep Num for arrows; release it for letters.

### Hold Num, then Z or slash (Symbols)

- QWERT and ASDFG give shifted digits except R: macOS region to clipboard (Ctrl + Cmd + Shift + 4). Use Num + Shift + R for `$`.
  Use Z with the mouse in the right hand. Use slash to free the left pinky.
- H J K L Tab give grave, minus, equals, left bracket and right bracket.
  I/O give `_`/`+`. Y = backslash, P = quote, U = Tab, M = right Option.
- X C V send Ctrl+X/C/V. Use slash as the layer key to free the left hand.
- Hold B as well for the original Adjust layer. Y through P select Bluetooth
  profiles. Avoid Q (bootloader) and the key right of L (clear bond).

### Hold Num, then Y (Fn)

- Q–R, A–F and Z–V give F1–F12 in groups of four.
- T / G / B control volume up / mute / volume down. H / J / O give Print Screen / Delete / F15.
- M / comma / period select previous track / play-pause / next track.

## K:03 shortcuts

Bottom row and angled thumbs from left to right, as seen from above:

    TG(Num)   Alt   [Num   Super   Space]   |   [Enter   Shift   Backspace]   RAlt   RGui

**Why these keys?** Linux first (`interplanetary`), macOS compatible, zero tap/hold.

- **Same core & thumbs as OP36** — `Num / Super / Space | Enter / Shift / Backspace`
  except K:03 keeps Shift + Tab on Num + B and `$` on Sym + R.
- **One-handed numbers under `QWERT` / `ASDFG`** — hold left outer thumb (`Num`)
  for momentary `1–5` / `6–0`, or tap `TG(Num)` (under `X`) to toggle the Num layer
  on/off with one hand.
- **Direct `F1–F12` top row** — `F1–F6 | F7–F12` sit across the top row on Base,
  giving 1-chord `Super + F8/F9` and `Ctrl + Alt + F1–F12` on Linux.
- **Direct Linux & gaming left edge** — outer column is `F1`, `Tab`, `LCtl`
  (matching `ctrl:nocaps`) and `LShift`. Toggle **Gaming** (`Fn + \`, i.e.
  `Num + Y + \`) to turn the top row into `Esc` + `1–5 | 6–0` + `` ` `` for
  Minecraft hotbar selection without blocking `WASD`.
- **Direct punctuation & Russian** — `\` (right of `P`), `'` (right of Tab, `э`), `;` (`Num + P`, `ж`),
  `[` (right of `B`, `х`), `]` (left of `N`, `ъ`), plain `/` (`.`); `` ` `` (`ё`)
  lives on `Sym + H` and `Sym + '`.
- **Linux WM & layout toggle** — `LCtl + Super` switches US/RU; `Super + QWERT/ASDFG`
  focuses workspaces 1–10; `Super + 1–0` tags workspaces via `Num + O + QWERT/ASDFG`
  (or `TG(Num)` + `Super + QWERT/ASDFG`); `Alt + Enter` opens a floating terminal;
  `Ctrl + Alt + L` locks.
- **Mac `rcmd` with no hold lag** — dedicated `RGui` (apps) and `RAlt` (windows) on
  the right bottom row. `Super` acts as Cmd, `Alt` as Option, `LCtl` as terminal Ctrl.
- **Symbols & Fn** — hold right pinky (`Sym`, right of `/`), `Num + Z`, or `Num + /`
  for Symbols; `Num + Y` or `Sym + B` for Fn + Media (plus brightness up/down on
  `[`/`]` and Gaming toggle on `\`).
