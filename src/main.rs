//! The command line of the studio root: `cst links --check` and
//! `cst links --schema`.

#![forbid(unsafe_code)]

use std::io::{ErrorKind, Write};
use std::process::ExitCode;

use cal::convention::Result;
use cal::convention::agent::Refusal;
use cst::links::{Links, State, schema};

/// The family's own links file: what `cst links --check` reads when no file is
/// named. It lies with the works, so a checkout may not have it; an example is
/// never read in its place.
const OWN: &str = "works/links.toml";

const USAGE: &str = "usage:
  cst links --check [<file>]   check a links file (default: works/links.toml)
  cst links --schema           print the JSON Schema of a links file
";

fn check(path: &str) -> Result<String> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        let reason = format!("{path}: {e}");
        match e.kind() {
            ErrorKind::NotFound if path == OWN => Refusal::not_found(format!(
                "{path}: there is no links file here; name one, such as conventions/examples/links.toml"
            )),
            ErrorKind::NotFound => Refusal::not_found(reason),
            ErrorKind::InvalidData => Refusal::invalid(reason),
            _ => Refusal::unavailable(reason),
        }
    })?;
    let links =
        Links::from_toml(&text).map_err(|r| Refusal::invalid(format!("{path}: {}", r.reason)))?;
    Ok(format!(
        "{path}: ok, {} pieces, {} links ({} built, {} designed, {} proposed)\n",
        links.pieces.len(),
        links.links().count(),
        links.count(State::Built),
        links.count(State::Designed),
        links.count(State::Proposed),
    ))
}

fn run(args: &[&str]) -> Result<String> {
    match args {
        ["links", "--check"] => check(OWN),
        ["links", "--check", path] => check(path),
        ["links", "--schema"] => Ok(schema()),
        ["--help" | "-h"] => Ok(USAGE.to_owned()),
        _ => Err(Refusal::invalid(format!(
            "unknown arguments {args:?}; see cst --help"
        ))),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match run(&args) {
        Ok(out) => match std::io::stdout().write_all(out.as_bytes()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        },
        Err(refusal) => {
            let problem = serde_json::to_string(&refusal).expect("a refusal serialises");
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}
