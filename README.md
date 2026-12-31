# cst

`cst` is studio: content that is captured from what is real and live. Inviting someone, recording a session, going live
and publishing it; video rooms, calls, podcasts.

This repository is the family's root. It holds what the studio pieces have in common and no service of its own.

## Where to start

| You want to know | Read |
|---|---|
| the shape every studio piece follows | [`docs/SHAPE.md`](docs/SHAPE.md) |
| what the pieces that have content hold, and what each would need to follow that shape | [`docs/PIECES.md`](docs/PIECES.md) |
| how a links file says what each studio piece talks to | [`conventions/examples/links.toml`](conventions/examples/links.toml), an example |
| the shape of the links file, and the deviations from `cal` | [`docs/CONVENTIONS.md`](docs/CONVENTIONS.md) |

## Interface

| Command | What it does |
|---|---|
| `cst links --check [<file>]` | checks a links file (default `works/links.toml` in the current directory) and prints the counts |
| `cst links --schema` | prints the JSON Schema of a links file (committed as `schema/links.schema.json`) |

A refusal is an RFC 9457 problem details object on standard error, with exit code 1. The command reads one file; it
opens no connection and changes nothing.

## Build and test

```sh
cargo run --locked -- links --check conventions/examples/links.toml
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo fmt --check
```

## Contents

| Path | What |
|---|---|
| `conventions/examples/links.toml` | an example links file; a family's own is `works/links.toml` |
| `schema/links.schema.json` | generated from the Rust types; a test fails when it is stale |
| `conventions/examples/links.json` | valid and invalid links files, each one checked by the tests |
| `src/`, `tests/it/` | the reader and checker, and its tests |

## Licence

The tools are `LGPL-3.0-only WITH LGPL-3.0-linking-exception`; see [LICENSE.md](LICENSE.md).
