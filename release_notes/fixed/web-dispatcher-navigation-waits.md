gpui_platform_web: Release foreground dispatcher waits when a document leaves
the page, and resume queued wake delivery when a cached page is restored,
preventing retired documents from retaining Wasm code across reloads.
