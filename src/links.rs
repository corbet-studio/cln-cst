//! The links file: per studio piece, what it talks to.
//!
//! The same types read TOML (`links.toml`) and JSON (the examples), and the
//! committed JSON Schema (`schema/links.schema.json`) is generated from them.
//! [`Links::check`] adds the rules a schema cannot say.

use std::collections::BTreeSet;

use cal::convention::Result;
use cal::convention::agent::Refusal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The version of the links file's shape.
pub const CONTRACT: u32 = 1;

/// The whole links file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Links {
    /// The version of this shape.
    #[schemars(extend("const" = 1))]
    pub contract: u32,
    /// The studio pieces that have a link, each listed once.
    #[schemars(length(min = 1))]
    pub pieces: Vec<Piece>,
}

/// One studio piece and its links.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Piece {
    /// The studio letter: the piece is `cst<letter>`.
    #[schemars(regex(pattern = r"^[a-z]$"))]
    pub letter: String,
    #[schemars(length(min = 1))]
    pub links: Vec<Link>,
}

/// One link of a piece.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Link {
    /// What the piece talks to.
    pub to: Target,
    /// What passes.
    #[schemars(regex(pattern = r"^[^\s\x00-\x1f]([^\x00-\x1f]*[^\s\x00-\x1f])?$"))]
    pub passes: String,
    /// By what it passes.
    pub by: By,
    pub state: State,
    /// Where the link is written.
    pub source: Source,
    /// Where the code is that does it. Given exactly when the state is `built`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = r"^[^\s\x00-\x1f]([^\x00-\x1f]*[^\s\x00-\x1f])?$"))]
    pub code: Option<String>,
}

/// What a link leads to: exactly one of a piece, a family or a system.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Target {
    /// One named piece: the family prefix and its letter, `exmp`.
    Piece(#[schemars(regex(pattern = r"^[a-z]{4}$"))] String),
    /// A whole family, where the source names no piece: `cal`.
    Family(#[schemars(regex(pattern = r"^[a-z]{3}$"))] String),
    /// Something that is not a family.
    System(#[schemars(regex(pattern = r"^[^\s\x00-\x1f]([^\x00-\x1f]*[^\s\x00-\x1f])?$"))] String),
}

/// By what something passes. `open` where no source names it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum By {
    Operation(
        #[schemars(regex(pattern = r"^[^\s\x00-\x1f]([^\x00-\x1f]*[^\s\x00-\x1f])?$"))] String,
    ),
    Event(#[schemars(regex(pattern = r"^[^\s\x00-\x1f]([^\x00-\x1f]*[^\s\x00-\x1f])?$"))] String),
    Standard(
        #[schemars(regex(pattern = r"^[^\s\x00-\x1f]([^\x00-\x1f]*[^\s\x00-\x1f])?$"))] String,
    ),
    Open,
}

/// How far a link is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum State {
    /// Code in a studio piece does it. It says nothing about a deployment.
    Built,
    /// Written in the family's page.
    Designed,
    /// Only proposed in a design draft.
    Proposed,
}

/// Where a link is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum Source {
    /// The studio family's page.
    #[serde(rename = "cst.md")]
    CstMd,
    /// Section 8 of the design draft.
    #[serde(rename = "design section 8")]
    DesignSection8,
}

/// The JSON Schema of a links file, as committed.
pub fn schema() -> String {
    let schema = schemars::schema_for!(Links);
    let mut text = serde_json::to_string_pretty(&schema).expect("a schema serialises");
    text.push('\n');
    text
}

fn line(value: &str, what: &str) -> Result<()> {
    if value.is_empty() || value != value.trim() || value.chars().any(char::is_control) {
        return Err(Refusal::invalid(format!(
            "{what}: {value:?} must be one non-empty line without outer spaces"
        )));
    }
    Ok(())
}

fn lowercase(value: &str, length: usize) -> bool {
    value.len() == length && value.bytes().all(|b| b.is_ascii_lowercase())
}

impl Links {
    /// Reads and checks a TOML links file.
    pub fn from_toml(text: &str) -> Result<Self> {
        let links: Links = toml::from_str(text)
            .map_err(|e| Refusal::invalid(format!("malformed links file: {e}")))?;
        links.check()?;
        Ok(links)
    }

    /// Reads and checks the same shape as JSON.
    pub fn from_json(value: serde_json::Value) -> Result<Self> {
        let links: Links = serde_json::from_value(value)
            .map_err(|e| Refusal::invalid(format!("malformed links: {e}")))?;
        links.check()?;
        Ok(links)
    }

    /// The rules of the file. The first broken one is the refusal.
    pub fn check(&self) -> Result<()> {
        if self.contract != CONTRACT {
            return Err(Refusal::invalid(format!(
                "contract {}: this program reads contract {CONTRACT}",
                self.contract
            )));
        }
        if self.pieces.is_empty() {
            return Err(Refusal::invalid("no piece is listed"));
        }
        let mut letters = BTreeSet::new();
        for piece in &self.pieces {
            if !lowercase(&piece.letter, 1) {
                return Err(Refusal::invalid(format!(
                    "letter {:?}: one of a to z",
                    piece.letter
                )));
            }
            if !letters.insert(piece.letter.as_str()) {
                return Err(Refusal::invalid(format!(
                    "studio letter {:?} is listed twice",
                    piece.letter
                )));
            }
            piece.check()?;
        }
        Ok(())
    }

    /// Every link with the letter of its piece.
    pub fn links(&self) -> impl Iterator<Item = (&str, &Link)> {
        self.pieces
            .iter()
            .flat_map(|p| p.links.iter().map(move |l| (p.letter.as_str(), l)))
    }

    /// How many links are in a state.
    pub fn count(&self, state: State) -> usize {
        self.links().filter(|(_, l)| l.state == state).count()
    }
}

impl Piece {
    fn check(&self) -> Result<()> {
        let name = format!("cst{}", self.letter);
        if self.links.is_empty() {
            return Err(Refusal::invalid(format!("{name}: no link")));
        }
        let mut seen = BTreeSet::new();
        for link in &self.links {
            match &link.to {
                Target::Piece(p) if !lowercase(p, 4) => {
                    return Err(Refusal::invalid(format!(
                        "{name}: piece {p:?}: four lowercase letters"
                    )));
                }
                Target::Piece(p) if *p == name => {
                    return Err(Refusal::invalid(format!("{name}: a link to itself")));
                }
                Target::Family(f) if !lowercase(f, 3) => {
                    return Err(Refusal::invalid(format!(
                        "{name}: family {f:?}: three lowercase letters"
                    )));
                }
                Target::System(s) => line(s, &format!("{name}: system"))?,
                Target::Piece(_) | Target::Family(_) => {}
            }
            line(&link.passes, &format!("{name}: passes"))?;
            match &link.by {
                By::Operation(v) | By::Event(v) | By::Standard(v) => {
                    line(v, &format!("{name}: by"))?
                }
                By::Open => {}
            }
            match (link.state, &link.code) {
                (State::Built, Some(code)) => line(code, &format!("{name}: code"))?,
                (State::Built, None) => {
                    return Err(Refusal::invalid(format!(
                        "{name}: a built link names its code"
                    )));
                }
                (_, Some(_)) => {
                    return Err(Refusal::invalid(format!(
                        "{name}: only a built link names code"
                    )));
                }
                (_, None) => {}
            }
            if !seen.insert((&link.to, &link.by, &link.passes)) {
                return Err(Refusal::invalid(format!("{name}: a link is listed twice")));
            }
        }
        Ok(())
    }
}
