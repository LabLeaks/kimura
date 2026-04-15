/**
@module KIMURA.SUBSTRATE.WIRE
Defines serialized boundaries for repo-local and user-local state so workflow modules never couple directly to storage shapes.
*/
// @implements KIMURA.SUBSTRATE.WIRE
/**
@module KIMURA.SUBSTRATE.WIRE.REGISTRY
Collects the concrete DTO modules that back repo-local and XDG-backed persistence without leaking storage detail upward.
*/
// @implements KIMURA.SUBSTRATE.WIRE.REGISTRY
mod runtime;
mod support;
mod task_file;

pub use runtime::{ExecutionAuthorizationStateDto, LocalRuntimeStateDto, WatchRuntimeStateDto};
pub use support::{RollupRecordDto, TaskIdStateDto, WorkspaceStateDto};
pub use task_file::TaskFileDto;
