#![allow(unused_imports)]

/**
@module KIMURA.TESTS.SUPPORT
Provides a shared harness for integration tests while keeping behavioral assertions in the concrete test modules instead of the helpers.
*/
// @implements KIMURA.TESTS.SUPPORT
/**
@module KIMURA.TESTS.SUPPORT.REGISTRY
Collects the shared integration-test harness helpers so test files can stay focused on behavior instead of setup plumbing.
*/
// @implements KIMURA.TESTS.SUPPORT.REGISTRY
pub mod exec;
pub mod task;
pub mod workspace;

pub use serde_json::Value as JsonValue;
pub use toml::Value;

pub use exec::*;
pub use task::*;
pub use workspace::*;
