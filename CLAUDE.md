# CLAUDE.md — Where She Asks to Fall

Read `AGENTS.md` first — it is the primary instruction file for this repo.
Do not assume another instruction file was auto-loaded. If anything here
conflicts with `AGENTS.md`, surface the conflict instead of silently
weakening the repo rules in `AGENTS.md`.

## Claude Code notes

- Skills: no `skills/` directory or `.claude/skills/` slot is evidenced
  in this repo's root listing. Do not assume one exists.
- Memory: no `.agents/memory/` or roadmap location is evidenced in this
  repo. Do not invent one.
- Preferred verification: the crate's test suite as reported in
  `AGENTS.md` (28 tests, canonical fixture state hash identical across
  runs) — reproduce that result before claiming a change is gated.
- Never weaken the consent contract in `AGENTS.md`: disclosed
  suggestion layer, Permission act before day 1, SURFACE always
  visible, aftercare ending every session.
