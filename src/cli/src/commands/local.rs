use std::path::Path;
use std::process::ExitCode;

use clap::Args;

use crate::config::find_repo_root;
use crate::error::{Result, TaskStateError};
use crate::lease::{acquire_task_lease, inspect_lease, release_lease};
use crate::local::{
    archive_active_try, clear_local_runtime, inspect_local_state, load_archived_try, promote_archived_try,
    restore_try_origin, start_do_state, start_try_state,
};
use crate::render::{render_lease_status, render_local_status, render_try_archive_result};
use crate::vcs::current_jj_commit_id_in;
use crate::workspace::{current_workspace_name, read_workspace_task_id, workspace_state_path};

fn active_task_for_workspace(repo_root: &Path, workspace_name: &str) -> Result<String> {
    let active_task_id = read_workspace_task_id(&workspace_state_path(repo_root, workspace_name));
    if active_task_id.is_empty() {
        return Err(TaskStateError::WorkspaceHasNoActiveTask {
            workspace: workspace_name.to_string(),
        }
        .into());
    }
    Ok(active_task_id)
}

fn ensure_task_lease(
    repo_root: &Path,
    workspace_name: &str,
    active_task_id: &str,
    description: &str,
) -> Result<()> {
    let existing = inspect_lease(repo_root, workspace_name)?;
    match existing.lease {
        Some(lease) if lease.task_id == active_task_id => Ok(()),
        Some(_) => Err(TaskStateError::LeaseAlreadyActive {
            workspace: workspace_name.to_string(),
        }
        .into()),
        None => {
            acquire_task_lease(repo_root, workspace_name, active_task_id, description)?;
            Ok(())
        }
    }
}

#[derive(Debug, Args)]
pub struct DoArgs {
    #[arg(long = "this", conflicts_with = "archived_try_id")]
    pub use_current_try: bool,

    #[arg(long = "try", conflicts_with = "use_current_try")]
    pub archived_try_id: Option<String>,

    #[arg(
        value_name = "description",
        num_args = 1..,
        required_unless_present_any = ["use_current_try", "archived_try_id"],
        conflicts_with_all = ["use_current_try", "archived_try_id"]
    )]
    pub description_parts: Vec<String>,
}

#[derive(Debug, Args)]
pub struct TryArgs {
    #[arg(value_name = "description", num_args = 1..)]
    pub description_parts: Vec<String>,
}

pub fn run_do(parsed: DoArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let workspace_name = current_workspace_name();
    let active_task_id = active_task_for_workspace(&repo_root, &workspace_name)?;
    let local = inspect_local_state(&repo_root, &workspace_name)?;

    match local.state {
        None => {
            if parsed.use_current_try {
                return Err(TaskStateError::NoActiveTry {
                    workspace: workspace_name,
                }
                .into());
            }
            if let Some(archived_try_id) = parsed.archived_try_id {
                let archived = load_archived_try(&repo_root, &active_task_id, &archived_try_id)?;
                if archived.task_id != active_task_id {
                    return Err(TaskStateError::ArchivedTryWrongTask {
                        try_id: archived.id,
                        task_id: archived.task_id,
                        active_task_id,
                    }
                    .into());
                }
                ensure_task_lease(&repo_root, &workspace_name, &active_task_id, &archived.description)?;
                promote_archived_try(&repo_root, &archived)?;
                let result = start_do_state(
                    &repo_root,
                    &workspace_name,
                    &active_task_id,
                    &archived.description,
                )?;
                println!("Promoted archived try into active do");
                println!();
                println!("{}", render_local_status(&result));
                return Ok(ExitCode::SUCCESS);
            }

            let description = parsed.description_parts.join(" ");
            ensure_task_lease(&repo_root, &workspace_name, &active_task_id, &description)?;
            let result = start_do_state(&repo_root, &workspace_name, &active_task_id, &description)?;
            println!("Started active do");
            println!();
            println!("{}", render_local_status(&result));
        }
        Some(state) if state.mode == crate::model::LocalMode::Do => {
            return Err(TaskStateError::ActiveLocalDo {
                workspace: workspace_name,
            }
            .into())
        }
        Some(state) => {
            if parsed.use_current_try {
                let result = start_do_state(
                    &repo_root,
                    &workspace_name,
                    &active_task_id,
                    &state.description,
                )?;
                println!("Promoted current try into active do");
                println!();
                println!("{}", render_local_status(&result));
                return Ok(ExitCode::SUCCESS);
            }

            let archived_current = archive_active_try(&repo_root, &state)?;
            if let Some(archived_try_id) = parsed.archived_try_id {
                let archived = load_archived_try(&repo_root, &active_task_id, &archived_try_id)?;
                if archived.task_id != active_task_id {
                    return Err(TaskStateError::ArchivedTryWrongTask {
                        try_id: archived.id,
                        task_id: archived.task_id,
                        active_task_id,
                    }
                    .into());
                }
                promote_archived_try(&repo_root, &archived)?;
                let result = start_do_state(
                    &repo_root,
                    &workspace_name,
                    &active_task_id,
                    &archived.description,
                )?;
                println!("{}", render_try_archive_result(&archived_current));
                println!();
                println!("Promoted archived try into active do");
                println!();
                println!("{}", render_local_status(&result));
                return Ok(ExitCode::SUCCESS);
            }

            restore_try_origin(&repo_root, &state)?;
            let description = parsed.description_parts.join(" ");
            let result = start_do_state(&repo_root, &workspace_name, &active_task_id, &description)?;
            println!("{}", render_try_archive_result(&archived_current));
            println!();
            println!("Started active do from try origin");
            println!();
            println!("{}", render_local_status(&result));
        }
    }

    Ok(ExitCode::SUCCESS)
}

pub fn run_try(args: TryArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let workspace_name = current_workspace_name();
    let active_task_id = active_task_for_workspace(&repo_root, &workspace_name)?;
    let description = args.description_parts.join(" ");
    let local = inspect_local_state(&repo_root, &workspace_name)?;

    match local.state {
        None => {
            ensure_task_lease(&repo_root, &workspace_name, &active_task_id, &description)?;
            let origin_commit_id = current_jj_commit_id_in(&repo_root)?;
            let result = start_try_state(
                &repo_root,
                &workspace_name,
                &active_task_id,
                &description,
                &origin_commit_id,
            )?;
            println!("Started try set");
            println!();
            println!("{}", render_local_status(&result));
        }
        Some(state) if state.mode == crate::model::LocalMode::Do => {
            let origin_commit_id = current_jj_commit_id_in(&repo_root)?;
            let result = start_try_state(
                &repo_root,
                &workspace_name,
                &active_task_id,
                &description,
                &origin_commit_id,
            )?;
            println!("Switched from active do into try mode");
            println!();
            println!("{}", render_local_status(&result));
        }
        Some(state) => {
            let archived = archive_active_try(&repo_root, &state)?;
            restore_try_origin(&repo_root, &state)?;
            let result = start_try_state(
                &repo_root,
                &workspace_name,
                &active_task_id,
                &description,
                &state.try_origin_commit_id,
            )?;
            println!("{}", render_try_archive_result(&archived));
            println!();
            println!("Started next try from shared origin");
            println!();
            println!("{}", render_local_status(&result));
        }
    }

    Ok(ExitCode::SUCCESS)
}

pub fn run_done() -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let workspace_name = current_workspace_name();
    let local = inspect_local_state(&repo_root, &workspace_name)?;
    let Some(state) = local.state else {
        return Err(TaskStateError::NoActiveLocalState {
            workspace: workspace_name,
        }
        .into());
    };
    if state.mode == crate::model::LocalMode::Try {
        return Err(TaskStateError::DoneWhileTryActive {
            workspace: workspace_name,
        }
        .into());
    }

    let lease = inspect_lease(&repo_root, &workspace_name)?;
    let Some(_lease) = lease.lease else {
        return Err(TaskStateError::NoActiveLease {
            workspace: workspace_name,
        }
        .into());
    };

    let local_result = clear_local_runtime(&repo_root, &workspace_name)?;
    let lease_result = release_lease(&repo_root, &workspace_name)?;
    println!("Closed active do");
    println!();
    println!("{}", render_local_status(&local_result));
    println!();
    println!("{}", render_lease_status(&lease_result));
    Ok(ExitCode::SUCCESS)
}
