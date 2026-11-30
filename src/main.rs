use anyhow::{Context, Ok, Result};
use git2::Repository;
use serde::{Deserialize, Serialize};
use std::{
    fs::{exists, read_to_string},
    path::{Path, PathBuf},
    process::Command,
};

use crate::config::BuilderConfig;
mod config;

fn main() -> Result<()> {
    let config = BuilderConfig::load()?;

    let output = Command::new("docker")
        .arg("image")
        .arg("ls")
        .output()
        .expect("Failed to execute command");

    let output = String::from_utf8_lossy(&output.stdout).into_owned();

    let images = output
        .lines()
        .filter_map(|line| {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 3 {
                Some(DockerImage {
                    name: parts[0].into(),
                    tag: parts[1].into(),
                    size: parts[2].into(),
                })
            } else {
                None
            }
        })
        .collect::<Vec<DockerImage>>();

    println!("{images:?}");

    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct DockerImage {
    name: String,
    tag: String,
    size: String,
}
