//! Tests of how the program hears that it has to stop.

#[cfg(unix)]
use std::process::Command;
#[cfg(unix)]
use std::time::Duration;

#[cfg(unix)]
use super::stop_signal;

/// The signal arrives after the program began to listen for it and before
/// anything waits for it: the moment between the line "serving" in the log
/// and the server's first turn. It must be kept, not lost, and it must not
/// end the process, which is here the process of these tests.
#[cfg(unix)]
#[tokio::test]
async fn a_signal_to_terminate_that_comes_before_anything_waits_for_it_is_kept() {
    let told_to_stop = stop_signal().expect("signals that can be listened for");

    let told = Command::new("kill")
        .args(["-TERM", &std::process::id().to_string()])
        .status()
        .expect("`kill` runs");
    assert!(told.success(), "`kill` ended with {told}");

    tokio::time::timeout(Duration::from_secs(60), told_to_stop)
        .await
        .expect("the signal was kept until something waited for it");
}
