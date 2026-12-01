#![allow(clippy::expect_used)]
// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh

// Single integration test binary that aggregates all test modules.
// The submodules live in `tests/all/`.
pub use codex_protocol::error;

mod suite;
