use anyhow::{Context, Result};
use git2::Repository;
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
