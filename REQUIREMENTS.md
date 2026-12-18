# Layout requirements

Use these for new boards and revisions. The archived Vial exports are references,
not examples that already meet every requirement.

## Keep familiar movements

- Prefer the same hand, finger and physical position across boards and systems.
  If Enter is on the right thumb, don't move it to the left pinky. Prefer
  left-thumb Space and right-thumb Backspace. Port by position, not matrix index.
- Keep QWERTY and the familiar X/C/V and Z positions. Prefer the usual
  one-handed cut, copy, paste and undo shortcuts. Document an alternative
  whenever a shortcut needs a different grip.
- Prefer HJKL arrows and N/M/comma for Home/Escape/End. Keep brackets, quotes,
  Tab, Delete, F1–F12, F15, media and board controls reachable.

## Fit the host

Windows and Linux are primary. Keep Ctrl available for editing and Super
available separately for window management. On macOS, prioritize Cmd for
shortcuts and Option for word movement and deletion. Keep real Ctrl reachable
for terminals. The OP36 is mostly a Mac board: Ctrl may live on a layer, and
a useful Mac-specific change can outweigh matching another board exactly.

Linux checks from the dotfiles (packages/dwl/config.h and
home/config/hypr/hyprland.lua):

- Super + QWERT / ASDFG focuses workspaces 1–10. Super + digits has a
  different binding. Preserve both, including a way to hold Super with Num.
- Check Super + X and Super + Shift + X. For dwl also check Super + H/J/K/L
  as letters, not arrows, and Super + Enter. Keep Super usable with a mouse.

## Prefer predictable keys

- Prefer direct keys and momentary layers over timed combos, home-row mods
  and tap/hold. Letters, Space, Enter and Backspace should fire on press.
- Keep Ctrl + Backspace, Cmd + Backspace and Option + Backspace possible.
  Hold Backspace for repeat, including with modifiers. Don't make Backspace
  double as the modifier it needs to combine with.
- If a proposal adds delay or changes normal hold, repeat or shortcut behavior,
  explain the cost and provide a non-timed alternative before adopting it.

## Keep the right hand on the mouse

- Require all ten digits with the left hand alone. Prefer a left-side layer
  key with QWERT = 12345 and ASDFG = 67890. Prefer one-handed symbols too.
- Except on the OP36, support gaming. Use Minecraft as the check: direct
  WASD, Shift and Space; move, sneak, jump and select hotbar slots without
  lifting the mouse hand. Check held movement across layer changes. If Num
  blocks movement, offer a gaming layer or dedicated number row.

## Test before calling a layout done

1. Save a clean export in a new board directory. Record model and configurator.
2. Type fast home-row rolls and spaces. Check for lag, reordering and stray
   modifiers. Check Enter, held Backspace and modifier + Backspace.
3. Test the host shortcuts above, one-handed digits, symbols and navigation.
   Release all layer keys and check that the next letter is plain.
4. Test gaming where applicable. Record any tradeoffs and alternatives.
5. Reconnect and compare a fresh export with the intended layout and settings.
   Keep the tested export alongside the original.
