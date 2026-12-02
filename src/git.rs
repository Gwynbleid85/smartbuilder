use anyhow::{Context, Result};
use git2::{Repository, StatusOptions};
use std::path::{Path, PathBuf};

pub(crate) fn get_repo_root_path(start: impl AsRef<Path>) -> Result<PathBuf> {
    let repo = Repository::discover(start)?;
    repo.workdir()
        .map(Path::to_path_buf)
        .context("Repository has no working tree")
}

pub(crate) fn get_current_commit(start: impl AsRef<Path>) -> Result<String> {
    let repo = Repository::discover(start)?;
    let commit = repo.head()?.peel_to_commit()?;
    Ok(commit.id().to_string())
}

pub(crate) fn is_worktree_clean(start: impl AsRef<Path>) -> Result<bool> {
    let repo = Repository::discover(start)?;
    let mut binding = StatusOptions::new();
    let options = binding
        .include_untracked(true)
        .recurse_untracked_dirs(true)
        .include_ignored(false)
        .include_unmodified(false);
    let statuses = repo.statuses(Some(options))?;
    Ok(statuses.is_empty())
}
