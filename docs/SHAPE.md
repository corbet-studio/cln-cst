# The shape of a studio piece

Studio captures what is real and live. A recording, a cut or a transcript that is kept is a creation in the same shape
as a generated one, so outlets and the media front end treat both alike. This page is the written convention; it is not
a library, and no family imports another family's crate for it.

No studio piece follows all of it today: [`PIECES.md`](PIECES.md).

## The shape

| Subject | Every studio piece | Form |
|---|---|---|
| ids it mints | UUID version 7 | RFC 9562, as `cal::convention::id` |
| a product's ids (a room, a booking) | stay the product's; kept beside ours, never used as ours | `cal::convention::external` |
| times | instants in UTC with milliseconds, the zone where the wall clock matters | RFC 9557 |
| events | published in the house envelope: source `/cst/<letter>`, type `cst.<noun>.<past verb>`, `data` holds ids and state only | CloudEvents 1.0, `cal::convention::envelope` |
| refusals | the six codes `not_allowed`, `needs_approval`, `invalid`, `not_found`, `conflict`, `unavailable` | RFC 9457, `cal::convention::agent::Refusal` |
| safe repeats | every changing operation takes a key | `Idempotency-Key` |
| operations | described by JSON Schema; OpenAPI when served over HTTP; offered to agents through a manifest | JSON Schema 2020-12, MCP |
| what is captured and kept | a take: a creation (below) | media's `CreationInfo` |
| going out | only an outlet publishes; a studio piece hands over ids and facts | |

`<letter>` is the piece's studio letter: `cstr` publishes with source `/cst/r`.

## A take is a creation

A take is what was captured, or cut from what was captured. Its public facts are media's `CreationInfo`, the answer of
`cgs.creation.info`, and its private record is media's `Recipe` beside it. The shapes and their schemas belong to the
`cgs` root; they are not copied here. The table below follows a design draft; what a member means for a take is this
repository's proposal.

| Member of `CreationInfo` | For a take |
|---|---|
| `contract` | the version of media's shape |
| `creation`, `version`, `previous` | a cut that replaces an earlier one is a new version of the same creation |
| `kind` | what was made, as the piece declares it (no kind is named yet) |
| `style`, `preset`, `profile` | what the piece was told to apply, if anything |
| `madeAt` | when the capture or the cut ended (RFC 9557) |
| `outputs` | one per file: `role`, an OCI content descriptor (`mediaType`, `digest`, `size`), `pixels`, `durationMs` |
| `alt` | the text alternative per language; required for anything one looks at |
| `captions` | WebVTT per language, where there is speech |
| `language` | BCP 47 |
| `rights` | `holder`, `license` (SPDX expression), `territories`, `audience`, `thirdParty` |
| `people` | a consent reference for every person heard or shown; empty means nobody is; a missing list is refused |
| `origin` | `generator` is the studio piece, with its version; `order` is open (below) |
| `parents` | what it was cut from: the creation and version of the recording |

| Rule of a take | Why |
|---|---|
| A capture's determinism is `recorded` | it cannot be made again; it is reused by its bytes |
| Its files are referred to by digest, never by a path or an address | one way to read a creation, whoever made it |
| `people` is filled before the take is handed on | real people are in captured material, unlike in most generated work |
| A transcript or summary kept as its own file is an output or a creation with the recording as parent | so it can be versioned and traced |

## Events of a piece

A piece publishes what happened to its own nouns, for example `cst.<noun>.<past verb>` from `/cst/<letter>`. The nouns
and verbs are named by each piece when it is built. Every event carries the house extensions (`causationid` or
`origin`, `actor`, `contract`, and `correlationid` for a run).

## Open

| Point | Why it is open |
|---|---|
| Whether a creation made by studio is announced as `cgs.creation.made` or as a `cst` event | `cal` ties an event's type to its source's family: `/cst/<letter>` can only publish `cst.*` types. Outlets listen for `cgs.creation.made` |
| `origin.order` of a take | media's shape has an order for every creation; a capture may have none (a booking, or a person pressing record) |
| Operation names | `cal`'s manifest accepts only `<family>.<slot>.<verb>` (`cst.r.start`); media's draft uses `<family>.<noun>.<verb>` (`cgs.creation.info`) |
| The new forms for media (OCI descriptor, SPDX, WebVTT, BCP 47) | not decided; the table above follows the draft |
| Where takes are stored, and who serves `cgs.creation.info` for them | not designed |
