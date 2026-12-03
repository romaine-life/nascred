//! The Rust half of side_by_side_windows_test.go: prints what this logon's reads answer,
//! `exists` (a NelsonNAS credential held) and `desktop` (a desktop session), for the Go
//! test to compare with its own. It reads; it writes nothing.

fn main() {
    #[cfg(windows)]
    println!(
        "exists={} desktop={}",
        nascred::exists(),
        nascred::desktop()
    );
}
