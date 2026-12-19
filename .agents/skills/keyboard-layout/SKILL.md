---
name: keyboard-layout
description: Edit and install this repo's keyboard layouts over USB. Use for key, layer, shortcut or timing changes to the K:03, OP36 or Vial 42-key split.
---

Work from the repository root. Read `REQUIREMENTS.md` and the board's shortcuts in `README.md`. Edit `k03/Typing.entlayout`, `op36/Typing.entlayout` or `vial-42/Untitled.vil`; leave the original exports alone. Preserve 64-bit IDs exactly (use Python, not JavaScript numbers). Entropy keymap indices follow `data.source_layout.keys`, not matrix order.

For an actual layout change, unless asked for a proposal or file-only edit, run `./kbd apply <board>` (`k03`, `op36` or `vial-42`) without a confirmation step. It backs up the affected state, applies differences and verifies readback. For comparison only, use `./kbd check <board>`.

Report verification and the printed restore command, if any. If disconnected, locked or unsupported, report the failure; don't switch boards, bypass locks or claim installation. USB readback isn't a physical typing test.
