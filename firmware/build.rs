//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The firmware's version from garden's buildstamp; **the pages, gzip-compressed into the image**;
//! a check of the sdkconfig's options that must be off ([`options_left_off`]); then the ESP-IDF
//! link arguments that esp-idf-sys computed, handed on to this binary.
//!
//! ## The pages
//!
//! Every file under `pages/` is compressed into `OUT_DIR/pages/<path>.gz`, and
//! `OUT_DIR/pages.rs` lists them, each with its path and its content type, as a table that
//! `src/pages.rs` includes: the board serves the pages from its flash, gzip-compressed
//! (protocol.md, "Transport"), and never compresses anything itself. A missing `pages/` makes an
//! empty table, so the firmware builds without it.
//!
//! **The docs' pictures the pages show** ([`DOC_PICTURES`]) join the table under their own names,
//! read from `doc/`: one copy of each picture, for the docs and the pages alike.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// **The pictures under `doc/` that the pages show**, each served at `/assets/<name>` as a file
/// of `pages/` would be: the PD trigger's guide, beside the supply on Home and in Set up's check.
/// tools/pages.py serves the same list from disk, and tools/check_pages.py holds the two lists
/// and the pages' references together.
const DOC_PICTURES: [&str; 1] = ["usb_pd.png"];

fn main() {
    buildstamp::stamp();
    pages();
    options_left_off();
    embuild::espidf::sysenv::output();
}

/// **The sdkconfig's options that must be off, checked**: an option that is on reaches the
/// firmware as a constant of `esp_idf_svc::sys`, which a `const` assert can test (src/health.rs
/// tests one so), but an option that is off leaves no constant at all. esp-idf-sys hands this
/// script the options that are on instead, each as a name, `esp_idf_` and the option's own in
/// lower case, which `embuild` reads (`cfg_args`): a name found there that must not be stops the
/// build, with the reason. The likely cause is an sdkconfig made before sdkconfig.defaults changed
/// (that file's first lines say how to have it made again).
fn options_left_off() {
    // `None`: esp-idf-sys handed over no options, and the firmware cannot build without them
    // anyway; nothing to check here.
    let options = match embuild::espidf::sysenv::cfg_args() {
        Some(options) => options,
        None => return,
    };
    // `get` answers `Some` for an option that is on.
    if options.get("esp_idf_esp_ipc_uses_callers_priority").is_some() {
        panic!(
            "CONFIG_ESP_IPC_USES_CALLERS_PRIORITY is on in this build's sdkconfig, which sdkconfig.defaults turns \
             off: the board's health waits for a read on core 0 once a second (src/health.rs), which must run \
             there at the highest priority. Remove target/riscv32imafc-esp-espidf/release/build/esp-idf-sys and \
             build again."
        );
    }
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
    // Each file's served path and where it is read from: the pages' own, then the docs'
    // pictures, which come only with pages to show them.
    let mut sources: Vec<(String, PathBuf)> = Vec::new();
    for relative in &files {
        sources.push((relative.clone(), source.join(relative)));
    }
    if source.is_dir() {
        for name in DOC_PICTURES {
            // A guard clause: a picture of the same name as a page file would be served twice.
            if files.iter().any(|relative| relative == name) {
                panic!("doc/{name} has the name of a file under pages/");
            }
            let path = PathBuf::from("../doc").join(name);
            println!("cargo:rerun-if-changed={}", path.display());
            sources.push((name.to_string(), path));
        }
    }
    // The table's order never changes between builds of the same files.
    sources.sort();
    let mut table = String::new();
    table.push_str("// Made by build.rs from the files under pages/ and the pictures of doc/ it names: never edited by hand.\n");
    table.push_str("pub static PAGES: &[Page] = &[\n");
    for (relative, path) in &sources {
        let bytes = fs::read(path).expect("a page file read");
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
