# The five pieces with code

What each piece holds, what it already follows of [`SHAPE.md`](SHAPE.md), and what it would need, as read from
their code. Their tests were not run for this list.

| Piece | What it is | Shape in one line |
|---|---|---|
| `cstk` | tokens of a video room: a library without I/O | nothing to publish; its errors are its own |
| `csth` | the calrs webhooks and the room lifecycle: a library without I/O | safe repeats yes; ids, refusals, events no |
| `cstm` | the room service: join tokens, host actions, serves the room page | the only service; answers in its own refusal shape, publishes no event |
| `cstw` | the room page in the browser (LiveKit), audio first | a page: publishes nothing, records nothing |
| `cstt` | takes: cutting and joining sound, a library and a command | works on files: a cut is not yet a creation, no ids, no events |

## cstk

| Holds | |
|---|---|
| `RoomId`, `Identity` | 128 random bits, 26 base32 characters |
| `LinkKey` | the HMAC link token of a room |
| `DisplayName` | the checked name a person gives |
| `RoomKeys`, `join_token`, `admin_token` | LiveKit tokens: 10 minutes for one room; 1 minute for the admin API |

| Already follows | Would need |
|---|---|
| no I/O | at an interface, its errors (`IdError`, `LinkError`, `NameError`, `KeysError`, `TokenError`) mapped to the six codes |
| a join token never carries an administrative grant | where a session is a noun of ours: a UUID v7 beside the random room name, not instead of it (the name is meant to be unguessable and to carry no time) |

It reads no secrets store: the caller hands it the keys.

## csth

| Holds | |
|---|---|
| `HookSecret` | checks calrs's HMAC signature |
| `AutoRequest`, `plan_mint`, `MintAnswer` | the meeting webhook: one room per booking, the link as the answer |
| `BookingEvent`, `plan_event`, `RoomRecord` | the booking webhooks and who may join when |

| Already follows | Would need |
|---|---|
| a repeated meeting webhook gives the same room; a delivery id is there to drop duplicates | refusals (`HookError`, `Refusal`) in the six codes |
| instants must carry an offset | times written as RFC 9557 (calrs's payload gives no zone) |
| keeps the booking's id, times, status and host addresses; never reads the guest | an id of ours for the session, with the booking's uid kept as calrs's id |
| | events from `/cst/h` when a session is created, changed or closed, with `origin` naming the webhook |
| | hosts as the house party form rather than bare addresses |

The designed link is a calendar event in JSCalendar through JMAP. What is built reads calrs's own webhook payloads.

## cstm

| Holds | |
|---|---|
| page listener | the room page, `status`, `token`, the host's sign-in and the host actions (end, remove, screen share) |
| hooks listener | `/hooks/mint`, `/hooks/booking` (through `csth`) |
| ops listener | `/healthz`, `/metrics` (Prometheus text) |
| state | PostgreSQL: rooms, deliveries, host sessions, sign-ins in flight, issued tokens |

| Already follows | Would need |
|---|---|
| webhooks and ending a meeting are safe to repeat | RFC 9457 refusals with the six codes. Today `{"error", "message"}` with its own words; `cstw` reads `error`, so keep it as an extension member or change both together |
| no guest name or address stored; none in logs | the fixed status of each code (today also 401, 413, 500, 502) |
| secrets from the environment or files, never in logs | events from `/cst/m` (session ended by a host, a person removed); it publishes none |
| | its operations described (JSON Schema, OpenAPI) and offered in a manifest; `Idempotency-Key` on changing ones |
| | RFC 9557 times in its answers and ids of ours for its nouns |

Its code also links to the LiveKit server (tokens and its admin API), the sign-in (OpenID Connect, for hosts),
PostgreSQL, and the page built by `cstw`.

## cstw

| Holds | |
|---|---|
| the room page | a static build around the LiveKit conference view, in English and German |
| sound first | a noise filter in the browser, jitter buffering and video that makes room for the voice |
| host panel | remove a person, allow a screen share, end the meeting |

| Already follows | Would need |
|---|---|
| language tags `en`, `de` | to read the RFC 9457 `type` (or keep reading the `error` extension) when `cstm` changes |
| acts on a stable refusal word, not on a sentence | nothing for events or ids: it publishes none |

For takes: the page shows nothing about recording, has no call that starts one, and collects no consent reference. A take of a meeting needs
`people` filled, and nothing in the room pieces can supply it today.

## cstt

| Holds | |
|---|---|
| `cstt-cut` | cuts recordings and joins generated pieces from one cut list: exact times, fades, ducking under speech, loudness; WAV in, WAV out, with marks that say what lies where |

| Already follows | Would need |
|---|---|
| works without a network and changes no source file | a cut as a creation (`CreationInfo`, `Recipe`) with the recordings as parents, and `people` filled |
| the cut list and its result have a JSON Schema and carry `contract` | its `Error` (`InvalidFormat`, `InvalidCutList`, `Io`) in the six codes at an interface |
| every fault of a cut list is reported before anything is written | film: a track takes sound only |

| To note | |
|---|---|
| speech to text moved to `corbet-ai/cair` | its packages kept their names (`cstt`, `cstt-local`, ...), so the package here is `cstt-cut` |
