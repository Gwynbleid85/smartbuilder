use anyhow::{Context, Result, bail};
use clap::Parser;
use cliclack::{input, intro, log, note, outro};
use git2::Repository;
use regex::Regex;
use std::{
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

use crate::config::{BuilderConfig, SEMVER_REGEX};
mod args;
mod config;

fn main() -> ExitCode {
    let _ = intro("SmartBuilder");

    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let _ = log::error(format!("{error:#}"));
            let _ = outro("");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let args = args::Args::parse();

    if args.configure {
        BuilderConfig::onboard()?;
        outro("Configuration completed successfully.")?;
        return Ok(());
    }

    let repo_root_path = get_repo_root_path(".")?;
    let config = BuilderConfig::load()?;

    note(
        "Last built version",
        config.last_version.as_deref().unwrap_or("None"),
    )?;

    let new_version = prompt_for_new_version(&config)?;

    run_build_and_push_job(&new_version, &repo_root_path, &config)?;

    config.update_last_build_info(&new_version, &get_current_commit(".")?)?;

    let image = console::style(format!("{}:{}", config.image_name, new_version))
        .bold()
        .for_stderr();

    outro(format!(
        "Build and push for {image} completed successfully."
    ))?;

    Ok(())
}

fn prompt_for_new_version(config: &BuilderConfig) -> Result<String> {
    let version = input("Input new version:")
        .default_input(config.last_version.as_deref().unwrap_or(""))
        .validate(|input: &String| {
            let re = Regex::new(SEMVER_REGEX).unwrap();
            if re.is_match(input) {
                Ok(())
            } else {
                Err("Version must be in valid semver format; like 1.0.0 or 1.0.0-alpha")
            }
        })
        .interact()
        .context("Could not read the Docker image name")?;

    Ok(version)
}

fn run_build_and_push_job(
    new_tag: &str,
    repo_root_path: &Path,
    config: &BuilderConfig,
) -> Result<()> {
    let full_image_name: String = format!(
        "{}/{}:{}",
        config.docker_registry, config.image_name, new_tag
    );
    let status = Command::new("docker")
        .arg("buildx")
        .arg("build")
        .arg("--platform")
        .arg(config.platforms.join(","))
        .arg("-t")
        .arg(&full_image_name)
        .arg("--push")
        .arg(repo_root_path)
        .status()?;

    if !status.success() {
        bail!("Build failed ");
    }

    Ok(())
}

fn get_repo_root_path(start: impl AsRef<Path>) -> Result<PathBuf> {
    let repo = Repository::discover(start)?;
    repo.workdir()
        .map(Path::to_path_buf)
        .context("Repository has no working tree")
}

fn get_current_commit(start: impl AsRef<Path>) -> Result<String> {
    let repo = git2::Repository::discover(".")?;
    let commit = repo.head()?.peel_to_commit()?;
    let commit_hash = commit.id().to_string();
    Ok(commit_hash)
}
