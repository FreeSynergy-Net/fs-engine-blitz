# Open work – fs-engine-blitz

- [ ] First push after the repo is created; the CI patch names the contract line by sha until the index carries it; the landing head has no `.fs/ci-patch.toml` and a lock from the index.
- [x] 29.12. Pixel rows (`tests/pixels.rs`): glyphs drawn, the trusted frame covers a client box, the AI mark in the accent, a struck-through line. Read the first CI run: if a row fails there, fix the row or the font loading, never skip it.
- [x] 29.12. The font is data: `data/fonts/DejaVuSans.ttf` and `-Bold.ttf` with their licence, registered in a font context without system fonts (`src/fonts.rs`).
- [ ] Draw shadow, rounded corner, translucency and gradient (CSS can) and turn the words in `data/engine-profile.toml` to `yes` one by one with a row each.
- [ ] The live host: a window with `blitz-shell` (events to `deliver_client`), after the picture path is rowed. Blitz and Bevy trees are large: one build at a time.
- [ ] The picture of a detail page (`picture_slot`): today the name is said, no image is made up.
- [ ] Move the "unsafe character" mapping to the one function of the contract if the contract offers a shared output floor; keep U+200C and U+200D for shaped text only when a row proves the shaper keeps them safe.
- [ ] 29.12. The CI patch pins `fs-core-value` 0564d4a1 (the format characters); that list now lives in `fs-core-characters`: follow the contract's landing and drop the pin.
- [ ] 29.12. Look-alike: a selected client item uses `accent-ink` on `accent`, the same look as the head of the trusted prompt and the AI mark. Trusted surfaces must be drawn only in the safe zone, or in a look no client block can take (a row that proves a client block can never produce the trusted look).
- [ ] 29.12. `Frame.width` and `Frame.height` are the root's width and height, but the PNG is (x + width) by (y + height): equal only when the root sits at 0,0. Make them the same (or refuse a root off the origin) and add a row with a root at a non-zero place.
- [ ] 29.12. Land head of this repo (security class, two rows): no `.fs/ci-patch.toml`, lock from the index, a tree-diff delta row against the rowed head.
