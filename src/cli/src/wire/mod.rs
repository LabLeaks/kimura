/**
@module KIMURA.SUBSTRATE.WIRE.REGISTRY
Wire-layer registry that assembles the on-disk DTO modules used for runtime and task serialization boundaries.
*/
// @implements KIMURA.SUBSTRATE.WIRE.REGISTRY
mod runtime;
mod support;
mod task_file;

pub use runtime::{ExecutionAuthorizationStateDto, LocalRuntimeStateDto, WatchRuntimeStateDto};
pub use support::{RollupRecordDto, TaskIdStateDto, WorkspaceStateDto};
pub use task_file::TaskFileDto;
