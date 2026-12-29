# fs-engine-blitz

The Blitz engine of the FreeSynergy compositor. It implements `EngineDraw` of `fs-core-engine`: a checked scene becomes a document of absolutely placed boxes in the colours of the theme, [Blitz](https://github.com/DioxusLabs/blitz) (foreign, used unchanged) lays it out with its CSS engine and paints it with its CPU renderer, and the frame is a PNG. No window, no GPU, no network.

Blocks drawn: `app-window`, `detail-page`, `empty-state`, `item`, `list`, `partial-notice`, `split`, `status-line`, `table`, `text`, `workbench`. Any other block is refused as `block-unsupported` before anything is built, so the compositor shows the partial notice. The profile (shadow, rounded corner, translucency, gradient: not drawn yet) is data in `crates/fs-engine-blitz/data/engine-profile.toml`.

Every text is cleaned (the unsafe characters of the contract become U+FFFD) and escaped, and no attribute holds client text.

Written with AI assistance (Claude), reviewed by the maintainers.
