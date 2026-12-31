use cal::convention::agent::Code;
use cst::links::{Links, State, schema};
use serde_json::{Value, json};

fn read(path: &str) -> String {
    let full = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{full}: {e}"))
}

fn validator() -> jsonschema::Validator {
    let schema: Value = serde_json::from_str(&read("schema/links.schema.json")).unwrap();
    jsonschema::meta::validate(&schema).expect("a valid JSON Schema 2020-12");
    jsonschema::draft202012::new(&schema).unwrap()
}

fn examples() -> Value {
    serde_json::from_str(&read("conventions/examples/links.json")).unwrap()
}

#[test]
fn the_example_links_file_passes_and_fits_the_schema() {
    let text = read("conventions/examples/links.toml");
    let links = Links::from_toml(&text).expect("conventions/examples/links.toml");
    let as_json = serde_json::to_value(&links).unwrap();
    assert!(validator().is_valid(&as_json));
    assert_eq!(Links::from_json(as_json).unwrap(), links);
}

/// The family's own links file. It is content and lies below `works/`, which a
/// public copy does not have: without the file its two tests check nothing.
fn own_links() -> Option<Links> {
    let path = format!("{}/works/links.toml", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).ok()?;
    Some(Links::from_toml(&text).expect("works/links.toml"))
}

/// Section 8 and `cst.md` give these letters a link, and no other.
#[test]
fn the_own_links_file_lists_every_connected_letter_once_in_order() {
    let Some(links) = own_links() else { return };
    let letters: String = links.pieces.iter().map(|p| p.letter.as_str()).collect();
    assert_eq!(letters, "abfghjknoprstux");
}

/// A link is `built` only where code was read; today that is the two calrs
/// webhooks of `csth`.
#[test]
fn only_the_calrs_webhooks_are_built() {
    let Some(links) = own_links() else { return };
    let built: Vec<&str> = links
        .links()
        .filter(|(_, l)| l.state == State::Built)
        .map(|(letter, _)| letter)
        .collect();
    assert_eq!(built, ["h", "h"]);
}

#[test]
fn the_committed_schema_is_current() {
    assert_eq!(
        read("schema/links.schema.json"),
        schema(),
        "stale: regenerate with `cargo run -- links --schema > schema/links.schema.json`"
    );
}

#[test]
fn every_valid_example_passes_the_check_and_the_schema() {
    let validator = validator();
    let examples = examples();
    let valid = examples["valid"].as_array().unwrap();
    assert!(!valid.is_empty());
    for example in valid {
        let links = &example["links"];
        let errors: Vec<String> = validator
            .iter_errors(links)
            .map(|e| e.to_string())
            .collect();
        assert!(errors.is_empty(), "{}: {errors:?}", example["what"]);
        let read =
            Links::from_json(links.clone()).unwrap_or_else(|r| panic!("{}: {r}", example["what"]));
        assert_eq!(&serde_json::to_value(read).unwrap(), links, "normal form");
    }
}

#[test]
fn every_invalid_example_is_refused_and_the_schema_agrees_where_it_says() {
    let validator = validator();
    let examples = examples();
    let invalid = examples["invalid"].as_array().unwrap();
    assert!(!invalid.is_empty());
    for example in invalid {
        let why = &example["why"];
        let links = &example["links"];
        let refusal = Links::from_json(links.clone()).expect_err(&why.to_string());
        assert_eq!(refusal.code, Code::Invalid, "{why}");
        assert_eq!(
            !validator.is_valid(links),
            example["refusedBySchema"].as_bool().unwrap(),
            "{why}: the schema"
        );
    }
}

fn refused(text: &str) -> String {
    let refusal = Links::from_toml(text).expect_err(text);
    assert_eq!(refusal.code, Code::Invalid);
    refusal.reason
}

const ONE: &str = r#"
contract = 1
[[pieces]]
letter = "s"
links = [{ to = { piece = "exmp" }, passes = "a show", by = "open", state = "designed", source = "cst.md" }]
"#;

#[test]
fn a_letter_listed_twice_is_refused() {
    Links::from_toml(ONE).unwrap();
    let twice = format!("{ONE}{}", &ONE[ONE.find("[[pieces]]").unwrap()..]);
    assert!(refused(&twice).contains("listed twice"));
}

#[test]
fn a_state_outside_the_three_is_refused() {
    let text = ONE.replace("\"designed\"", "\"planned\"");
    assert!(refused(&text).contains("planned"));
}

#[test]
fn a_malformed_file_is_refused() {
    for text in [
        "contract = ",
        "[[pieces]\nletter = \"s\"",
        "contract = \"one\"",
        "not toml at all",
        "",
    ] {
        assert!(refused(text).contains("malformed"), "{text:?}");
    }
    // A key given twice is a TOML error.
    let text = ONE.replace("by = \"open\"", "by = \"open\", by = \"open\"");
    assert!(refused(&text).contains("malformed"));
}

#[test]
fn a_refusal_prints_as_problem_details() {
    let refusal = Links::from_json(json!({"contract": 2, "pieces": []})).unwrap_err();
    let problem = serde_json::to_value(&refusal).unwrap();
    assert_eq!(problem["type"], "/problems/invalid");
    assert_eq!(problem["status"], 422);
}
