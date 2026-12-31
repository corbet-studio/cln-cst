use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn cst(args: &[&str]) -> Output {
    cst_in(Path::new(ROOT), args)
}

fn cst_in(folder: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cst"))
        .args(args)
        .current_dir(folder)
        .output()
        .unwrap()
}

fn problem(output: &Output) -> Value {
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    serde_json::from_slice(&output.stderr).unwrap()
}

fn file(name: &str, content: &[u8]) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&path, content).unwrap();
    path
}

#[test]
fn check_passes_on_the_committed_example() {
    let output = cst(&["links", "--check", "conventions/examples/links.toml"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let said = String::from_utf8(output.stdout).unwrap();
    assert!(
        said.starts_with("conventions/examples/links.toml: ok, 2 pieces, "),
        "{said}"
    );
}

/// Run in folders of its own, so that it says the same with and without the
/// works of the checkout.
#[test]
fn without_a_named_file_the_own_links_file_is_read_or_said_to_be_missing() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("own-links");
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("works")).unwrap();

    let said = problem(&cst_in(&folder, &["links", "--check"]));
    assert_eq!(said["type"], "/problems/not-found");
    let detail = said["detail"].as_str().unwrap();
    assert!(
        detail.starts_with("works/links.toml: there is no links file here"),
        "{detail}"
    );

    std::fs::copy(
        format!("{ROOT}/conventions/examples/links.toml"),
        folder.join("works/links.toml"),
    )
    .unwrap();
    let output = cst_in(&folder, &["links", "--check"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let said = String::from_utf8(output.stdout).unwrap();
    assert!(
        said.starts_with("works/links.toml: ok, 2 pieces, "),
        "{said}"
    );
}

#[test]
fn check_refuses_a_bad_file_with_problem_details_and_exit_1() {
    let path = file(
        "twice.toml",
        b"contract = 1\npieces = [{ letter = \"s\", links = [] }]\n",
    );
    let said = problem(&cst(&["links", "--check", path.to_str().unwrap()]));
    assert_eq!(said["type"], "/problems/invalid");
    assert!(said["detail"].as_str().unwrap().contains("twice.toml: "));

    let path = file("bytes.toml", &[0xff, 0xfe]);
    let said = problem(&cst(&["links", "--check", path.to_str().unwrap()]));
    assert_eq!(said["type"], "/problems/invalid");
}

#[test]
fn a_missing_file_is_not_found() {
    let said = problem(&cst(&["links", "--check", "no-such-file.toml"]));
    assert_eq!(said["type"], "/problems/not-found");
}

#[test]
fn unknown_arguments_are_refused() {
    for args in [&["links"][..], &[][..], &["links", "--fix"][..]] {
        assert_eq!(problem(&cst(args))["type"], "/problems/invalid");
    }
}

#[test]
fn schema_prints_the_committed_schema() {
    let output = cst(&["links", "--schema"]);
    assert_eq!(output.status.code(), Some(0));
    let committed = std::fs::read(format!("{ROOT}/schema/links.schema.json")).unwrap();
    assert_eq!(output.stdout, committed);
}
