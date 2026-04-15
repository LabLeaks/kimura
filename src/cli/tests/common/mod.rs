#![allow(unused_imports)]

/**
@area KIMURA.TESTS.SUPPORT
Provides a shared harness for integration tests while keeping behavioral assertions in the concrete test modules instead of the helpers.
*/
/**
@module KIMURA.TESTS.SUPPORT.REGISTRY
Collects the shared integration-test harness helpers so test files can stay focused on behavior instead of setup plumbing.
*/
// @fileimplements KIMURA.TESTS.SUPPORT.REGISTRY
pub mod exec;
pub mod task;
pub mod workspace;

pub use serde_json::Value as JsonValue;
pub use toml::Value;

pub use exec::*;
pub use task::*;
pub use workspace::*;
