# Changelog

## 0.2.1

- Textbook README: tile-format contract, conservation-ratio derivation (including CR > 1), eigensolver limits, near-miss routing. No API or behaviour change; invariant tests added.

## 0.2.0

- Eigenvalues were wrong for many matrices (the rotation angle had the wrong sign). Numbers from `conservation`, `room_alignment` and `critical_tiles` change.
- The conservation ratio can be over 1. The old range came from the wrong numbers.
- A confidence that is not a number from 0 to 1 is a parse error. A missing one is still 0.0.
- A field given twice is a parse error, and `to_markdown` removes line breaks from fields.
- `load_dir` refuses two tiles with one id, and reads files in name order.
- `room_alignment` is NaN for an unknown or empty room, and `missing_bridges` lists such pairs.
- A matrix that is not square or not finite gives NaN instead of a panic.
