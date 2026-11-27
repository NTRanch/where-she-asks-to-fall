# Benchmarks

Machine: primo, 13th Gen Intel Core i7-13620H, 16 threads, 62 GiB RAM; cargo 1.100.0 (Arch rust 1:1.100.0-1).
Harness: hand-rolled on `std::time` (`benches/hot_paths.rs`, `harness = false`), zero new dependencies. Benches run in the bench (release) profile; examples run in the dev profile.
Load caveat: primo was under heavy multi-lane load when these numbers were measured (2026-11-27 night). Treat every number as a baseline, not a peak figure.


Workload definitions (the crate's design fixture, `run_design_fixture`: the first protocol block compressed into ten injected calendar days):

- `design_fixture`: one fixture run = 41 steps, repeated 201 times.
- `twin_run_determinism`: two fixture runs plus a trajectory-hash compare.

Measured (2026-11-27):

- design_fixture: 201 reps in 54.7 ms — **272.3 µs/rep**
- twin_run_determinism: 2 runs in 272.9 µs, hashes equal

Example (`examples/headless_run.rs`): `steps=41 hash=1857cd634200ec9e state_hash=c61148c2fb666721`, identical on re-run.
