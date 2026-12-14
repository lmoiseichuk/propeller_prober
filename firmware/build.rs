//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The firmware's version from garden's buildstamp; **the pages, gzip-compressed into the image**;
//! then the ESP-IDF link arguments that esp-idf-sys computed, handed on to this binary.
//!
//! ## The pages
//!
//! Every file under `pages/` is compressed into `OUT_DIR/pages/<path>.gz`, and
//! `OUT_DIR/pages.rs` lists them, each with its path and its content type, as a table that
//! `src/pages.rs` includes: the board serves the pages from its flash, gzip-compressed
//! (protocol.md, "Transport"), and never compresses anything itself. A missing `pages/` makes an
//! empty table, so the firmware builds without it.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

fn main() {
    buildstamp::stamp();
    pages();
    embuild::espidf::sysenv::output();
}

/// Compress every file of `pages/` and write the table that lists them.
fn pages() {
    let source = PathBuf::from("pages");
    // A change anywhere in the folder builds the table again: Cargo scans a directory named
    // here for any file changed in it.
    println!("cargo:rerun-if-changed=pages");
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("Cargo sets OUT_DIR"));
    let mut files = Vec::new();
    if source.is_dir() {
        collect(&source, &source, &mut files);
    }
    // The table's order never changes between builds of the same files.
    files.sort();
    let mut table = String::new();
    table.push_str("// Made by build.rs from the files under pages/: never edited by hand.\n");
    table.push_str("pub static PAGES: &[Page] = &[\n");
    for relative in &files {
        let bytes = fs::read(source.join(relative)).expect("a page file read");
        let compressed = gzip(&bytes);
        let target = out.join("pages").join(format!("{relative}.gz"));
        fs::create_dir_all(target.parent().expect("a file has a folder")).expect("the folder made");
        fs::write(&target, &compressed).expect("the compressed file written");
        table.push_str(&format!(
            "    Page {{ path: {relative:?}, content_type: {content_type:?}, gzip: include_bytes!({target:?}) }},\n",
            content_type = content_type(relative),
            target = target.to_string_lossy(),
        ));
    }
    table.push_str("];\n");
    fs::write(out.join("pages.rs"), table).expect("the table written");
}

/// Every file under `folder`, as a path relative to `root` with `/` between its parts.
fn collect(root: &Path, folder: &Path, files: &mut Vec<String>) {
    let entries = fs::read_dir(folder).expect("the pages folder read");
    for entry in entries {
        let path = entry.expect("a folder entry").path();
        if path.is_dir() {
            collect(root, &path, files);
            continue;
        }
        let relative = path.strip_prefix(root).expect("under the root");
        // `components` splits the path into its parts, joined here with `/` whatever the host.
        let parts: Vec<String> = relative.components().map(|part| part.as_os_str().to_string_lossy().into_owned()).collect();
        files.push(parts.join("/"));
    }
}

/// The bytes gzip-compressed at the best level: done once, at build time.
fn gzip(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    encoder.write_all(bytes).expect("compressed in memory");
    encoder.finish().expect("compressed in memory")
}

/// A file's type, from its extension.
fn content_type(path: &str) -> &'static str {
    let extension = match path.rsplit_once('.') {
        Some((_, extension)) => extension.to_ascii_lowercase(),
        None => String::new(),
    };
    match extension.as_str() {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ico" => "image/x-icon",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}
