# Conventions

The house convention is `cal`'s (`corbet-cal/cal`, `CONVENTIONS.md`, pinned in `Cargo.toml`). How studio pieces use
it is in [`SHAPE.md`](SHAPE.md). This page holds the data shape this repository owns and where it differs from `cal`.

## The links file

TOML (`works/links.toml`; an example is `conventions/examples/links.toml`) or the same shape as JSON (`conventions/examples/links.json`). Schema:
`schema/links.schema.json`. Every file carries `contract = 1`.

| Member | Type | Meaning |
|---|---|---|
| `contract` | `1` | the version of this shape |
| `pieces[].letter` | one of `a` to `z` | the studio piece `cst<letter>` |
| `pieces[].links[].to` | one of `{piece}`, `{family}`, `{system}` | a named piece (`exmp`), a whole family where no piece is named (`cal`), or something that is not a family |
| `.passes` | one line | what passes |
| `.by` | `{operation}`, `{event}`, `{standard}` or `"open"` | by what it passes; `open` where no source says |
| `.state` | `built`, `designed`, `proposed` | see below |
| `.source` | `cst.md` or `design section 8` | where the link is written: the family's page, or section 8 of a design draft |
| `.code` | one line | where the code is; given exactly when the state is `built` |

| State | Meaning |
|---|---|
| `built` | code in a studio piece does it. It says nothing about a deployment |
| `designed` | written in the family's page |
| `proposed` | only proposed in section 8 of the design draft |

A link stands once, under the studio piece that its source names on the left. `source` is where the link itself is
written; `by` may come from section 8 where `cst.md` names no mechanism.

## Rules `cst links --check` adds to the schema

| Refused |
|---|
| a studio letter listed twice |
| a link of a piece to itself |
| a `built` link without `code`, or `code` on any other link |
| the same link (target, mechanism and what passes) twice under one piece |

Every refusal is `cal`'s `invalid` (a missing file is `not_found`, an unreadable one `unavailable`).

## Deviations from `cal`

| Deviation | Why |
|---|---|
| The names of this file's members and values are plain lowercase words, and `source` is the text `cst.md` or `design section 8` | it is a declaration people edit, not an interface between families |
| No envelope, id, grant or idempotency key is used here | the root runs nothing and publishes no event; `cal` is used for its refusal shape |

What does not fit between `cal` and the studio shape is in [`SHAPE.md`](SHAPE.md), "Open".
