/**
@module KIMURA.SUBSTRATE.WIRE.TASK_RUNTIME
Defines the repo-local runtime sidecar DTO for mutable frozen-task workflow state so the task contract file can stay immutable after first start.
*/
// @fileimplements KIMURA.SUBSTRATE.WIRE.TASK_RUNTIME
use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::model::{
    AcceptanceStatus, ArchivedTryState, CheckState, CloseoutState, DoCheckpoint, JjBinding,
    RedoableUndoneDoState, TaskFile, TaskStatus,
};

use super::task_file::{
    ArchivedTryStateDto, CheckStateDto, CloseoutStateDto, DoCheckpointDto, JjBindingDto,
    RedoableUndoneDoStateDto,
};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AcceptanceRuntimeStatusDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub status: AcceptanceStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TaskRuntimeStateDto {
    pub status: TaskStatus,
    pub has_forks: bool,
    pub jj: JjBindingDto,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub do_history: Vec<DoCheckpointDto>,
    #[serde(default)]
    pub redoable_undone_do: RedoableUndoneDoStateDto,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub archived_tries: Vec<ArchivedTryStateDto>,
    #[serde(default)]
    pub check: CheckStateDto,
    #[serde(default)]
    pub closeout: CloseoutStateDto,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub acceptance_statuses: Vec<AcceptanceRuntimeStatusDto>,
}

impl TaskRuntimeStateDto {
    pub fn overlay_onto(self, task: &mut TaskFile) {
        task.status = self.status;
        task.has_forks = self.has_forks;
        task.jj = JjBinding::from(self.jj);
        task.do_history = self
            .do_history
            .into_iter()
            .map(DoCheckpoint::from)
            .collect();
        task.redoable_undone_do = RedoableUndoneDoState::from(self.redoable_undone_do);
        task.archived_tries = self
            .archived_tries
            .into_iter()
            .map(ArchivedTryState::from)
            .collect();
        task.check = CheckState::from(self.check);
        task.closeout = CloseoutState::from(self.closeout);

        let acceptance_statuses = self
            .acceptance_statuses
            .into_iter()
            .map(|item| (item.id, item.status))
            .collect::<HashMap<_, _>>();
        for item in &mut task.acceptance {
            if let Some(status) = acceptance_statuses.get(&item.id) {
                item.status = *status;
            }
        }
    }
}

impl From<&TaskFile> for TaskRuntimeStateDto {
    fn from(value: &TaskFile) -> Self {
        Self {
            status: value.status,
            has_forks: value.has_forks,
            jj: value.jj.clone().into(),
            do_history: value
                .do_history
                .clone()
                .into_iter()
                .map(Into::into)
                .collect(),
            redoable_undone_do: value.redoable_undone_do.clone().into(),
            archived_tries: value
                .archived_tries
                .clone()
                .into_iter()
                .map(Into::into)
                .collect(),
            check: value.check.clone().into(),
            closeout: value.closeout.clone().into(),
            acceptance_statuses: value
                .acceptance
                .iter()
                .map(|item| AcceptanceRuntimeStatusDto {
                    id: item.id.clone(),
                    status: item.status,
                })
                .collect(),
        }
    }
}
