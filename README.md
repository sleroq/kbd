# Split keyboard layouts

[Requirements for future layouts](REQUIREMENTS.md) · [OP36 shortcuts](#op36-shortcuts)

| Board | Configurator | Typing layout | Other export |
| --- | --- | --- | --- |
| 42-key split (model unconfirmed) | Vial | [Untitled.vil](vial-42/Untitled.vil) | [Earlier variant](vial-42/default-new.vil) |
| Ergohaven OP36 (RMK/Rynk) | [Entropy](https://github.com/ergohaven/entropy) | [Typing.entlayout](op36/Typing.entlayout) | [Before customization](op36/Before.entlayout) |

Back up the connected keyboard first. Load only a matching board's file.
In Entropy, choose **OP36 → Import layout** and include settings. To undo the
customization, import **Before.entlayout** with settings. The earlier Vial
variant is a separate layout, not a factory backup.

## OP36 shortcuts

Thumb keys from left to right, as seen from above:

    Num    Cmd    Space    |    Enter    Shift    Backspace

Slash is the only tap/hold key. Tap `/` for slash or hold Shift and tap `/`
for `?`. Hold `/` for 200 ms, then press an app letter for rcmd (Right Cmd).
Slash fires on release and no longer repeats. For immediate slash and repeat,
restore the plain `/` binding on the base layer in Entropy.

Hold Backspace to repeat. Cmd is Super on Linux. For Cmd+X/C/V/Z,
use the left middle thumb and the usual letters. Shift moved to the right
thumb to make room for left-hand digits. This is the Mac-first board.

### Hold Num (left outer thumb)

| Press | Result |
| --- | --- |
| Q W E R T | 1 2 3 4 5 |
| A S D F G | 6 7 8 9 0 |
| H J K L | Left, Down, Up, Right |
| N M comma | Home, Escape, End |
| U I | Page Down, Page Up |
| X / C | Option / Ctrl |
| V / B | Tab / Delete |
| O / semicolon | Cmd (Super) / right Option |
| P / period | Print Screen / F15 |
| Z or slash | Hold for Symbols |
| Y | Hold for Fn |

- **Word movement:** hold Num + X and tap H or L. Add Shift for selection.
- **Delete:** hold Num + X for Option or Num + C for Ctrl, then press or
  hold Backspace. Cmd + Backspace works directly.
- **Cmd + Tab:** hold Num + O, then tap V. Num + O also gives Super + digits
  without pressing two left thumb keys together.

### Hold Num, then Z or slash (Symbols)

- QWERT and ASDFG give shifted digits. On US English: `! @ # $ %` and `^ & * ( )`.
  Use Z with the mouse in the right hand. Use slash to free the left pinky.
- H J K L semicolon give grave, minus, equals, left bracket and right bracket.
  Add Shift for their shifted forms. Y = backslash, P = quote, U = Tab.
- X C V send Ctrl+X/C/V. Use slash as the layer key to free the left hand.
- Hold B as well for the original Adjust layer. Y through P select Bluetooth
  profiles. Avoid Q (bootloader) and semicolon (clear bond).

### Hold Num, then Y (Fn)

- Q–R, A–F and Z–V give F1–F12 in groups of four.
- T / G / B control volume up / mute / volume down.
- M / comma / period select previous track / play-pause / next track.
