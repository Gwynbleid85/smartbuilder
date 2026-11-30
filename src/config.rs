use anyhow::{Context, Ok, Result};
use git2::Repository;
use serde::{Deserialize, Serialize};
use std::{
    fs::{exists, read_to_string},
    path::{Path, PathBuf},
};

const CONFIG_FILE_NAME: &str = "builder_config.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuilderConfig {
    image_name: String,
}

impl BuilderConfig {
    pub fn load() -> Result<BuilderConfig> {
        let root = find_repo_root()?;
        let config_file_path = root.join(CONFIG_FILE_NAME);

        let exists = exists(&config_file_path)?;

        let config = if exists {
            load_config_from_file(&config_file_path)?
        } else {
            run_onboarding_flow()?
        };

        Ok(config)
    }
}

fn find_repo_root() -> Result<PathBuf> {
    let repo = Repository::discover(".")?;
    repo.workdir()
        .map(Path::to_path_buf)
        .context("Repository is bare")
}

fn load_config_from_file(path: &Path) -> Result<BuilderConfig> {
    let raw_config = read_to_string(path)?;

    let config: BuilderConfig = serde_json::from_str(&raw_config)?;

    Ok(config)
}

fn run_onboarding_flow() -> Result<BuilderConfig> {
    unimplemented!()
}
