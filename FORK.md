# rf-gpui: rustyfiles' fork of GPUI

A fork of `zed-industries/gpui` (branch `rf` on top of upstream `main`, started at bcff3921, version 0.3.0).
rustyfiles patches every `gpui*` crate by path (or git) to this repository; `origin` stays upstream, so
`git fetch origin && git rebase origin/main` brings upstream's work in.

Every change we carry is one commit and one row here: what it does, why (the rustyfiles issue or the
measurement), and where. A change that upstream already has is not carried; it is listed at the end
with the upstream commit, so nobody ports it twice.

## What we carry

| Change | Why | Where |
|---|---|---|
| The link name is `rf_gpui` | gpui-kit 1.0 names `gpui-fast` as an optional dependency, which also links `gpui`; Cargo refuses two crates with one link name even when one is unused | `crates/gpui/Cargo.toml`, `build.rs`, `gpui_renderer_metal/build.rs` |
| `compat/gpui-component`: gpui-component 1.0.0 with one line changed | it built `FontFeatures` by its old public field; upstream made the field private (`FontFeatures::new`) | `compat/gpui-component/src/time/time_field.rs` |
| A window past 16384 px keeps a surface at the limit | Direct3D 11 makes no surface larger than 16384 px a side; a larger window failed ResizeBuffers and the rebuild failed again and ended the app (rustyfiles #2394) | `crates/gpui_renderer_d3d11/src/directx_renderer.rs` (`try_resize`) |
| A missing DXGI debug layer is no error | without Windows' optional Graphics Tools the debug interface is missing (0x887A002D); it was logged as an error and warned about again in every debug start | `crates/gpui_renderer_d3d11/src/directx_devices.rs` (`check_debug_layer_available`) |
| The interface draws on the graphics chip the primary monitor is on | on a laptop with two chips Windows lists the discrete one first, which drew the interface at a cost, copied every frame to the other chip and had no Desktop Duplication (Discord 2026-12-14); a choice in Windows' graphics settings is still followed | `crates/gpui_renderer_d3d11/src/directx_devices.rs` (`adapters_in_order`), `Cargo.toml` (`Win32_System_Registry`) |
| Fonts without hinting are drawn with a light automatic hinter | DirectWrite grid-fits a TrueType font only with its own instructions and a CFF font only with each glyph's stem hints; many CFF fonts have none (Cal Sans UI: "ozero" read "oZero" at 13 px). Every CFF face and every TrueType face without instructions is drawn with skrifa's light automatic hinter (vertical only) and filled by zeno into the mask; instructed fonts, color fonts, simulated faces and emoji stay with DirectWrite. `GPUI_AUTOHINT=0` turns it off. Adds `skrifa` 0.50 and `zeno` 0.3.3 (both already in the lockfile) | `crates/gpui_platform_windows/src/autohint.rs`, `src/direct_write.rs` (`autohint_face`, `raster_bounds`, `rasterize_glyph`) |
| An optional frame-time log, `GPUI_FRAME_LOG=<path>` | benchmarks need the start of every frame and what it cost: one line `t_ms<TAB>draw_ms` per frame; no cost without the variable. The old fork timed the whole frame callback; here it is the renderer's draw and present, the one place a frame is drawn | `crates/gpui_renderer_d3d11/src/frame_log.rs`, `directx_renderer.rs` (`D3D11Renderer::draw`) |

## Already upstream (not carried)

| Change of the old fork | Upstream |
|---|---|
| `b348429` The path textures are made when a window draws its first path | upstream draws paths through the tile pipeline (`path_tile_pipeline`, the curve and paint buffers) and has no window-sized intermediate or multisample path textures at all: `crates/gpui_renderer_d3d11/src/directx_renderer.rs` |
| `77cdc99` Right-to-left glyph runs are placed right to left | `aadb652f` (#429): the text renderer's `DrawGlyphRun` places an odd bidi level's glyphs leftwards from the baseline origin: `crates/gpui_platform_windows/src/direct_write.rs` |
| `5fa44c2` part (1): the system font collection is asked for without the check for updates | `GetSystemFontCollection(false, .., false)` in `DirectWriteTextSystem::new` and in the fallback lookup: `crates/gpui_platform_windows/src/direct_write.rs` |
