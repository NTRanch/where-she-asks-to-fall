# AGENTS.md — Where She Asks to Fall

## What this repo is

Where She Asks to Fall — an 18+ game (adults only; all characters
depicted are adults, per the README). A 100-day hypnosis training
protocol played in the first person — you are the trainee; there is
no separate heroine.

This repo holds the game's systems core, the `torogao-fall` crate
(version 0.2.0, edition 2024, Rust 1.85, BSD-2-Clause per
`Cargo.toml`): clean-room systems for the Torogao remake programme —
the 100-day Surrender Curriculum protocol as data + systems. No
studied-game assets, text, or code, per the crate description.

## Status (per the README)

In development — systems crate gated, no playable build yet. The
crate is built and gated: the full 100-day table, the four-beat day
loop, the six layers' meters and exit conditions, calendar pacing,
mantra checks, and the versioned save vocabulary as pure state
transitions over one RON data file. 28 tests, 0 failures; the
canonical fixture's state hash is identical across runs. The playable
shell — the Torogao engine binding for native Linux and Android — is
the next rung. Design and build records live in `docs/`.

## The protocol, as the README states it

- 100 days in 10 blocks of 10, calendar-paced: one new protocol day
  unlocks per real calendar day; practice days and finished content
  replay freely, but the counter only moves when the calendar does.
- Six layers, six keepers, six methods: Lux (being watched), Yui
  (rope / fractionation), Piper (ledger / protocol), Sloane
  (stimulus pairing), Alma (ritual service), Prima (total immersion;
  her Spiral closes the hundred days). Each layer keeps two of the
  Surrender Curriculum's ten lessons; each lesson anchors a ten-day
  block.
- A day has four beats: the anchor check, the layer's activity, the
  day's session, then one line written to the protocol ledger.
- One save vocabulary carries the whole protocol: the day counter, a
  10-bit mask of installed cues, six meters (Depth, Craving, Yes,
  Pairing, Ritual, Spiral), and the pacing date — the same inputs
  replay to the same state on Linux and Android.
- Voice mantra checks in Piper's layer are verified on-device by
  local speech-to-text; voice is processed on the device and never
  stored.

## Consent contract (README — do not weaken)

- The session audio carries a disclosed subliminal suggestion layer
  under the audible lesson; the suggestion is disclosed in the README
  and in the game itself, never hidden.
- An 18+ gate and a Permission act come before day 1; the Permission
  act creates the day counter.
- A SURFACE control stops any session in one press, is on screen at
  all times, and is never hidden.
- Every session ends on an aftercare screen.
- Consent furniture is mechanics, not a menu.

## Layout

- `src/` — the crate; `src/main.rs` is the `fall-smoke` bin.
- `data/` — the RON data file the systems run over.
- `tests/` — the test suite (28 tests per the README status).
- `docs/` — `DESIGN.md`, `INTAKE.md`, `PHORGE-PLAN.md`, `S4-REPORT.md`.
- `flake.nix` / `flake.lock` — reproducible dev environment (fleet pin).

## Build and test

`Cargo.toml` names the package and the `fall-smoke` bin
(`src/main.rs`); dependencies are `ron = "0.8"` and `serde` with
derive. The README evidences a gated crate with a passing test suite
but names no explicit build/test command in the evidence pack — use
the standard cargo routes for this crate (`cargo build`,
`cargo test`) and confirm against the crate before treating them as
the gate of record.

## Memory and skills

- No `.ai/` roadmap, `.agents/memory/` directory, or `skills/`
  directory is shown in this repo's root listing. Do not invent one.
