# Branch `rf-rtl`: rf-gpui with a right-to-left layout, for 3Efiles

`rf` of gelenmedya/rf-gpui (the revision rustyfiles pins), plus the right-to-left layout 3Efiles (github.com/3EGY/3Efiles) uses
for Arabic, Hebrew and Persian. Every change is marked `3Efiles` in the code:

- `crates/gpui/src/rtl.rs` (new): `set_layout_rtl` / `layout_rtl`, `mirrored_text_align`, and `rtl_breaks`.
- `taffy.rs`, `absolute_layout`: while the layout is right to left every node's x is mirrored inside its parent, across the
  parent's width or its content's when that is wider (`mirror_width`). An absolutely positioned node with a `left` or `right`
  offset keeps its physical place, as in CSS.
- `elements/text.rs`, `prepaint`: text aligned left is placed aligned right and the other way round.
- `text_system.rs`, `shape_text` / `cut_rtl_paragraphs`: a paragraph holding right-to-left text is cut into lines in reading
  order, at spaces, by its real shaped width.
- `window.rs`: `Window::keep_left_to_right` (a dock island keeps its own layout) and `Window::is_layout_rtl`.

Nothing changes until the application calls `set_layout_rtl(true)`. To follow rustyfiles, merge the `rf` revision it pins into
this branch and point 3Efiles' `Cargo.toml` at the merge.
