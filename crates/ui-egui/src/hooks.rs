/// Told every frame whether any tab has unsaved work, or an OCR review is not yet accepted or
/// rejected, so a host page can warn before leaving.
pub type HostDirtyFn = Box<dyn FnMut(bool)>;

/// Delivers a saved document to an embedding web page: name, the document's own path, bytes, and
/// whether Save As was requested. The path is the one the host page opened the document with
/// (`pdfcraft:open` with a `path`), `None` for a file from the computer or a new document, so the
/// page can tell its own document from any other.
pub type HostSaveFn = Box<dyn Fn(&str, Option<&str>, &[u8], bool) -> Result<(), String>>;

/// Files a host page sent with the path it keeps them under: (name, path, bytes).
pub type PathInbox = std::sync::Arc<std::sync::Mutex<Vec<(String, String, Vec<u8>)>>>;
