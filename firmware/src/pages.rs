//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The pages, from the board's flash** (protocol.md, "Transport" and "The pages"): every file
//! under `firmware/pages/`, gzip-compressed when the firmware is built (build.rs), served as it
//! is with `Content-Encoding: gzip`. The stand's pages are one document whose views have
//! protocol.md's addresses: each of those addresses answers `index.html`, and the document
//! shows the view that matches it, so moving between views never closes the page's WebSocket.

/// One file of the pages.
pub struct Page {
    /// Its path under `pages/`, `/` between folders: `index.html`, `js/shell.js`.
    pub path: &'static str,
    pub content_type: &'static str,
    /// Its bytes, gzip-compressed.
    pub gzip: &'static [u8],
}

// The table build.rs wrote: `include!` pastes a file's Rust in here as if typed.
include!(concat!(env!("OUT_DIR"), "/pages.rs"));

/// The file at a path under `pages/`.
pub fn find(path: &str) -> Option<&'static Page> {
    // `iter().find` walks the table until a file has that path: a few dozen at most.
    PAGES.iter().find(|page| page.path == path)
}

/// **The document a view's address answers**, `index.html`: `/`, `/setup`, `/run`,
/// `/experiments`, `/results/<id>` and `/device`. `None` for any other address, and when the
/// firmware was built without pages.
pub fn view(address: &str) -> Option<&'static Page> {
    // The query, if any, does not choose the view.
    let path = match address.split_once('?') {
        Some((path, _)) => path,
        None => address,
    };
    let is_view = matches!(path, "/" | "/setup" | "/run" | "/experiments" | "/device") || path.starts_with("/results/");
    match is_view {
        true => find("index.html"),
        false => None,
    }
}
