/**
@module KIMURA.TESTS.SUPPORT.REGISTRY
Shared integration-test registry that re-exports the common process, task, and workspace harness helpers.
*/
// @implements KIMURA.TESTS.SUPPORT.REGISTRY
#![allow(unused_imports)]

pub mod exec;
pub mod task;
pub mod workspace;

pub use serde_json::Value as JsonValue;
pub use toml::Value;

pub use exec::*;
pub use task::*;
pub use workspace::*;
