//! Headless run: demonstrates torogao-fall's deterministic core — the design fixture (`run_design_fixture`, ten compressed protocol days), printing the step count and the run's trajectory and final-state hashes. Expected output: one line `steps=<n> hash=<16 hex digits> state_hash=<16 hex digits>`; running it twice prints identical hashes.
use torogao_fall::run_design_fixture;

fn main() {
    match run_design_fixture() {
        Ok(run) => println!(
            "steps={} hash={:016x} state_hash={:016x}",
            run.steps_executed, run.trajectory_hash, run.final_state_hash
        ),
        Err(e) => {
            eprintln!("headless_run failed: {e}");
            std::process::exit(1);
        }
    }
}
