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
| The drop effect shown over a window is the application's (`dnd_hint::set`), with Ctrl, Shift and Alt overriding like File Explorer | the stock drop target reports "copy" for every drag, so a same-volume drop never showed "move"; `Drop` still returns COPY so a source never deletes originals | `crates/gpui_platform_windows/src/dnd_hint.rs`, `window.rs` (`WindowsDragDropHandler`) |
| The effect a drag is answered with is one the source allows (COPY, MOVE, LINK in that order when the wanted one is not); `dnd_hint::allowed()` shows the application what the source allows while it handles the drop | a source that allows only COPY, such as rustyfiles' own drag of files extracted from an archive, was refused by Windows when the answer was MOVE (a same-volume drop), and the drop did nothing | `crates/gpui_platform_windows/src/dnd_hint.rs` (`choose`, `for_drop`), `window.rs` (`WindowsDragDropHandler`) |
| A drag that carries no `CF_HDROP`, only files held inside the source, is handed to a reader the application registers (`dnd_hint::set_virtual_reader`): asked for the paths the files will have while the drag is over a window, and to write them at the drop | such a drag (a mail's attachment, an image dragged out of a browser) was refused by the stock drop target | `crates/gpui_platform_windows/src/dnd_hint.rs` (`read_virtual`), `window.rs` (`read_drag_paths`) |
| The application can keep the files of a drop that the source takes away (`dnd_hint::set_drop_keeper`): it is given the dropped paths inside `IDropTarget::Drop`, before its handlers run, and returns the paths to go on with (the same, or copies) | a PDF editor drags pages as files it makes in `%TEMP%` and removes once the drag is over, but the copy runs after the drop has returned: "the system cannot find the file specified" (rustyfiles issue 590) | `crates/gpui_platform_windows/src/dnd_hint.rs` (`keep_dropped`), `window.rs` (`WindowsDragDropHandler::Drop`) |
| A window destroyed with a drag over it tells the drop target helper the drag left, before its drop target is revoked | the helper is one for all the windows of the thread and shows the drag's picture; a window destroyed under a drag never got `DragLeave`, so the file icon stayed on the screen for as long as the process lived (rustyfiles issue 80, Alt+Tab in the middle of a drag). Measured with a probe: `DragEnter`, then the window destroyed, left a visible `SysDragImage` window; with `DragLeave` first, none | `crates/gpui_platform_windows/src/window.rs` (`DRAG_OVER`, `leave_drag_before_closing`), `window/events.rs` (`handle_destroy_msg`) |
| A drop that arrives while a mouse button is still held is not taken: it is answered with no effect and told to the application as the drag leaving | a source can take the button for released too early; rustyfiles issue 1072: passing over a folder tab could move the files into that tab's folder before the button was released | `crates/gpui_platform_windows/src/window.rs` (`mouse_button_held`, `WindowsDragDropHandler::Drop`) |
| A drag made with the right mouse button is told to the application: `dnd_hint::right_button()` while it handles the drop | File Explorer asks what to do with the items (Copy here, Move here, Create shortcuts here) after a right-button drag; the button is up by the drop, so it is read from the key state while the drag moves (rustyfiles discussion 528) | `crates/gpui_platform_windows/src/dnd_hint.rs` (`note_keys`, `right_button`), `window.rs` (`WindowsDragDropHandler`) |
| The drop reads `CF_HDROP` again; when the paths differ from `DragEnter`'s, `Exited` and a new `Entered` go out before `Submit` | WinRAR gives a bare file name during the drag and extracts into `%TEMP%\Rar$DRa...` only when the paths are read at the drop, so dropping from it failed with "file not found"; File Explorer drags are unchanged | `crates/gpui_platform_windows/src/window.rs` (`WindowsDragDropHandler::Drop`, `read_hdrop_paths`) |
| A window destroyed from outside (an owned window goes with its owner) revokes its OLE drop target in `WM_DESTROY`, while the HWND is valid; a window with no registration is not an error | `WindowsWindow::drop` returns early for a destroyed window, so the drop target kept the window's state and its GPU buffers alive for good (about 28 MB per closed window, rustyfiles issue 3) | `crates/gpui_platform_windows/src/window/events.rs` (`handle_destroy_msg`), `window.rs` (`revoke_drag_drop`) |
| An input event the app could not be given (it is borrowed at that moment) is answered as not handled, not as handled | the default result says "handled", so the platform layer swallowed it: a click on a caption button did nothing and the close button needed a second click (rustyfiles issue 31, "RefCell already borrowed" before each second click) | `crates/gpui/src/window.rs` (`on_input` in `Window::new`) |

## Already upstream (not carried)

| Change of the old fork | Upstream |
|---|---|
| 4f03d45: the pointer leaving a window is told to the elements (`MouseExited`) | `b63557cb` gpui_platform_windows: Send `MouseExited` when the pointer leaves a window (#326), in `handle_mouse_leave_msg` |
