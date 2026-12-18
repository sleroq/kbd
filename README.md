# Keyboard layout requirements

Use the same typing and navigation positions across boards. The 42-key layout
is the original reference. The OP36 is the reference for boards without outer
columns.

## Layout files

| Board | Configurator | Typing layout | Other export |
| --- | --- | --- | --- |
| 42-key split (model unconfirmed) | Vial | [Untitled.vil](vial-42/Untitled.vil) | [Earlier variant](vial-42/default-new.vil) |
| Ergohaven OP36 (RMK/Rynk) | [Entropy](https://github.com/ergohaven/entropy) | [Typing.entlayout](op36/Typing.entlayout) | [Before customization](op36/Before.entlayout) |

Back up the connected keyboard first. Load only a matching board's file.
In Entropy, choose **OP36 → Import layout** and include settings. To undo the
change, import **Before.entlayout** with settings. The earlier Vial variant
is a separate layout, not a factory backup.

## What the next keyboard should support

- Keep QWERTY, punctuation and Space on key-down. No home-row modifiers.
- Keep Space, Enter and Backspace on thumbs. Prefer dedicated Shift and Cmd.
- Ctrl+V and Cmd+V must work without pausing before V. If Ctrl shares a
  thumb key, resolve the hold when the next key goes down, not on timeout.
- Hold the middle right thumb (Num) for numbers and navigation. Release it
  to return to typing. Keep the positions below, even if layer numbers change.
- Keep symbols, both Option keys, Tab, Delete, F1–F12, F15, volume and
  playback accessible. Preserve the board's device controls separately.

### Shared positions

| Hold | Press | Result |
| --- | --- | --- |
| Num | Q W E R T | 1 2 3 4 5 |
| Num | A S D F G | 6 7 8 9 0 |
| Num | H J K L | Left, Down, Up, Right |
| Num | N M , | Home, Escape, End |
| Num | U I | Page Down, Page Up |
| Symbols | J K L ; | Minus, equals, left bracket, right bracket |

## OP36 quick reference

Thumb keys, left to right as seen from above:

    Shift     Cmd      Space    |    Enter     Num     Backspace
                                   Symbols           Ctrl     (hold)

Enter and Backspace taps fire on release. The hold threshold is 250 ms.
**Hold on other key press** is on. Press Backspace first, then V while still
holding Backspace for Ctrl+V. Holding Backspace alone gives Ctrl, not repeat.

- **Num + V / B**: Tab / Delete. **Num + X / C**: left / right Option.
- **Hold Enter** for Symbols: Q = Tab, W = F15, Y = backslash, H = grave,
  P or slash = quote, A / Z = left / right Option.
- **Hold Num + Y** for Fn: Q–R, A–F and Z–V give F1–F12 in groups of four.
  T / G / B control volume up / mute / volume down. M / comma / period
  select previous track / play-pause / next track.
- **Hold Enter + B** for the original Adjust layer. Y through P select
  Bluetooth profiles. Avoid Q (bootloader) and semicolon (clear bond).

## Test a new board

1. Save its original export in a new board directory. Record the model and
   configurator. Port by physical position, not matrix index.
2. Type fast rolls across ASDF and JKL; and check that letters appear on
   press. Try Space between rolls. Check for dropped or reordered letters.
3. Try quick Ctrl+V and Cmd+V in a scratch document. Check Enter and
   Backspace taps separately, then type immediately after each tap.
4. Check digits, HJKL, Escape, brackets and shifted braces. Release all
   layer keys and confirm the next letter is plain.
5. Reconnect, export again and compare the mappings and timing settings.
   Save the tested layout alongside the original. Note any tradeoffs here.
