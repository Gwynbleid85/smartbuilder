use anyhow::{Context, Result};
use clap::Parser;
use cliclack::{input, intro, log, note, outro};
use regex::Regex;
use std::process::ExitCode;

use crate::config::{BuilderConfig, SEMVER_REGEX};

mod args;
mod config;
mod docker;
mod git;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let mut message = format!("{error:#}");
            if console::Term::stderr().is_term() {
                // Leave space for cliclack's three-column prefix and the last column.
                message = cliclack::termwrap(&message, 4);
            }
            let _ = log::error(message);
            let _ = outro("");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let args = args::Args::parse();
    let _ = intro("smartbuilder");

    match args.command {
        args::Command::Build => {
            build()?;
            outro("Bye!")?;
            Ok(())
        }
        args::Command::Configure => {
            BuilderConfig::onboard()?;
            outro("Configuration completed successfully.")?;
            Ok(())
        }
    }
}

fn build() -> Result<()> {
    assert_empty_worktree()?;

    let repo_root_path = git::get_repo_root_path(".")?;
    let config = BuilderConfig::load()?;

    note(
        "Last built version",
        config.last_version.as_deref().unwrap_or("None"),
    )?;

    let new_version = prompt_for_new_version(&config)?;

    docker::run_build_and_push_job(&new_version, &repo_root_path, &config)?;

    config.update_last_build_info(&new_version, &git::get_current_commit(".")?)?;

    let image = console::style(format!("{}:{}", config.image_name, new_version))
        .bold()
        .for_stderr();

    log::success(format!(
        "\"{image}\" build and push completed successfully."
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

fn assert_empty_worktree() -> Result<()> {
    if !git::is_worktree_clean(".")? {
        return Err(anyhow::anyhow!(
            "Git worktree is not clean. Please commit or stash your changes before building."
        ));
    }

    Ok(())
}
