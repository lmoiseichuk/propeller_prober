//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The firmware's report.rs on a card's folder of the desktop**: results.json written into an
//! experiment's folder by the very file the board runs at an experiment's end and on `report
//! id=<id>` (protocol.md, "The report"), the folder standing in for the card.
//! tools/test_results.py runs it beside crates/experiment's own example on every shape, and asks
//! for the two results.json to be the same, byte for byte.
//!
//! ```text
//! cargo run --example report -- <card folder> <id> [base=<id>|-]
//! ```
//!
//! **The card folder** holds `experiments/`, as the card does, the experiment's folder
//! `experiments/<id>/` in it. **The base** is the one the experiment's config.json names, found
//! beside it on that card; `base=<id>` names another, which must be there, and `base=-` reports
//! against none, as the console's `report` takes them. `made` is `null`, and `made_by` is `host`,
//! as the crate's example writes them. The event's words are printed, its duration the desktop's;
//! a refusal goes to the standard error as the board's `error report` line words it. Exit status:
//! 0 written, 1 refused, 2 a mistake on the command line.

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use experiment::results::Base;
use firmware_host::drivers::card;
use firmware_host::report;

/// What the command line asks for.
struct Asked {
    card: PathBuf,
    id: String,
    base: Base,
}

fn main() -> ExitCode {
    let asked = match read_arguments(env::args().skip(1).collect()) {
        Ok(asked) => asked,
        Err(why) => {
            eprintln!("{why}");
            eprintln!("usage: cargo run --example report -- <card folder> <id> [base=<id>|-]");
            return ExitCode::from(2);
        }
    };
    // The folder is this thread's card from here on, and stays when the card is let go at the end:
    // `_card` keeps the value alive until `main` returns, where a bare `_` would drop it at once.
    let _card = card::use_folder(&asked.card);
    let started = Instant::now();
    match report::write(&asked.id, &asked.base, None, "host") {
        Ok(written) => {
            let duration_ms = started.elapsed().as_millis();
            println!("{}", report::written_text(&asked.id, &written, duration_ms));
            ExitCode::SUCCESS
        }
        Err(refused) => {
            eprintln!("error report code={} text={}", refused.code, refused.text);
            ExitCode::from(1)
        }
    }
}

/// **The command line**: the card's folder, the experiment's id, then `base=` if any.
fn read_arguments(arguments: Vec<String>) -> Result<Asked, String> {
    // A *slice pattern* names each shape of the list it takes: two words, or three.
    let (card, id, base) = match arguments.as_slice() {
        [card, id] => (card, id, Base::Recorded),
        [card, id, base] => {
            let base = match base.strip_prefix("base=") {
                Some("-") => Base::None,
                Some(named) if !named.is_empty() => Base::Named(named.to_string()),
                _ => return Err(format!("{base}: base=<id>, or base=- for none")),
            };
            (card, id, base)
        }
        _ => return Err("a card folder and an experiment's id".to_string()),
    };
    // The console refuses an experiment as its own base before it sends the job, in any case of
    // its letters, as the card's FAT tells none apart: so does this.
    match &base {
        Base::Named(named) if named.eq_ignore_ascii_case(id) => {
            return Err(
                "an experiment is not its own base: base=- reports against none".to_string(),
            );
        }
        _ => {}
    }
    Ok(Asked {
        card: PathBuf::from(card),
        id: id.clone(),
        base,
    })
}
