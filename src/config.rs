use anyhow::{Context, Result, anyhow, bail};
use cliclack::{confirm, input, intro, log, multiselect};
use git2::Repository;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::{
    fs::{exists, read_to_string, write},
    path::{Path, PathBuf},
};

const CONFIG_FILE_NAME: &str = "builder_config.json";
const TARGET_PLATFORMS: [&str; 2] = ["linux/amd64", "linux/arm64"];
pub const SEMVER_REGEX: &str = r"^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-((?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\.(?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*))*))?(?:\+([0-9a-zA-Z-]+(?:\.[0-9a-zA-Z-]+)*))?$";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuilderConfig {
    pub image_name: String,
    #[serde(default)]
    pub platforms: Vec<String>,
    pub docker_registry: String,
    pub last_version: Option<String>,
    pub last_build_time: Option<String>,
    pub last_build_commit: Option<String>,
}

impl BuilderConfig {
    pub fn load() -> Result<BuilderConfig> {
        let root = find_repo_root()?;
        let config_file_path = root.join(CONFIG_FILE_NAME);

        let exists = exists(&config_file_path)?;

        let config = if exists {
            load_config_from_file(&config_file_path)?
        } else {
            bail!(
                "Config file not found. Please run `smartbuilder configure` to create a new configuration."
            )
        };

        Ok(config)
    }

    pub fn onboard() -> Result<BuilderConfig> {
        let root = find_repo_root()?;
        let config_file_path = root.join(CONFIG_FILE_NAME);

        if exists(&config_file_path)?
            && !confirm("Are you sure you want to replace the existing config file?")
                .initial_value(false)
                .interact()?
        {
            bail!("Configuration cancelled. The existing file was not changed.");
        }

        let config = run_onboarding_flow(&config_file_path)?;

        Ok(config)
    }

    pub fn update_last_build_info(&self, version: &str, commit: &str) -> Result<()> {
        let mut new_config = self.clone();
        new_config.last_version = Some(version.to_string());
        new_config.last_build_commit = Some(commit.to_string());
        new_config.last_build_time = Some(chrono::Utc::now().to_rfc3339());

        save_config(
            &find_repo_root().unwrap().join(CONFIG_FILE_NAME),
            &new_config,
        )?;

        // Commit the updated config
        confirm("Do you want to commit config file changes?")
            .initial_value(true)
            .interact()?
            .then(commit_config_changes)
            .transpose()?;

        Ok(())
    }
}

fn find_repo_root() -> Result<PathBuf> {
    let repo = Repository::discover(".")?;
    repo.workdir()
        .map(Path::to_path_buf)
        .context("Repository is bare (no working directory found)")
}

fn load_config_from_file(path: &Path) -> Result<BuilderConfig> {
    let raw_config = read_to_string(path)?;

    serde_json::from_str(&raw_config).map_err(|_| {
        anyhow!(
            "Could not parse configuration. Run `smartbuilder configure` to fix your configuration."
        )
    })
}

fn run_onboarding_flow(path: &Path) -> Result<BuilderConfig> {
    intro("smartbuilder configuration")?;

    let config = prompt_for_config()?;
    save_config(path, &config)?;

    Ok(config)
}

fn prompt_for_config() -> Result<BuilderConfig> {
    let image_name: String = input("Docker image name:")
        .validate(|input: &String| {
            if input.trim().is_empty() {
                return Err("Enter a Docker image name.");
            }

            // name must be lowercase
            if input != &input.to_lowercase() {
                return Err("Docker image name must be lowercase.");
            }
            Ok(())
        })
        .interact()
        .context("Could not read the Docker image name")?;

    let platform_items = TARGET_PLATFORMS.map(|platform| (platform, platform, ""));
    let platforms = multiselect("Docker target platforms:")
        .items(&platform_items)
        .required(true)
        .interact()
        .context("Could not read the Docker target platforms")?;

    let last_version: String = input("What was the last built version")
        .validate(|input: &String| {
            if input.trim().is_empty() {
                return Err("Enter the last built version.");
            }

            let re = Regex::new(SEMVER_REGEX).unwrap();
            if re.is_match(input) {
                Ok(())
            } else {
                Err("Version must be in valid semver format.")
            }
        })
        .interact()
        .context("Could not read the last built version")?;

    let docker_registry: String = input("Docker registry url:")
        .required(true)
        .interact()
        .context("Could not read the Docker registry url")?;

    Ok(BuilderConfig {
        image_name: image_name.trim().to_owned(),
        platforms: platforms.into_iter().map(str::to_owned).collect(),
        docker_registry: docker_registry.trim().to_owned(),
        last_version: Some(last_version),
        last_build_time: None,
        last_build_commit: None,
    })
}

fn save_config(path: &Path, config: &BuilderConfig) -> Result<()> {
    let json =
        serde_json::to_string_pretty(config).context("Could not serialize builder config")?;
    write(path, format!("{json}\n")).with_context(|| format!("Could not save {}", path.display()))
}

fn commit_config_changes() -> Result<()> {
    let repo = Repository::discover(".")?;
    let mut index = repo.index()?;
    index.add_path(Path::new(CONFIG_FILE_NAME))?; // Path relative to the repository root.
    index.write()?; // Save the staging area to disk.

    let tree = repo.find_tree(index.write_tree()?)?;
    let parent = repo.head()?.peel_to_commit()?;
    let signature = repo.signature()?; // Uses Git's configured name and email.

    repo.commit(
        Some("HEAD"),
        &signature,
        &signature,
        "chore(build): Update builder configuration with last build info",
        &tree,
        &[&parent],
    )
    .context("Failed to commit the updated configuration")?;

    log::info("Updated config file committed")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    use std::fs;

    #[test]
    fn loads_config_with_only_required_fields() {
        let config: BuilderConfig =
            serde_json::from_str(r#"{"image_name":"rust:1.85","docker_registry":"docker.io"}"#)
                .unwrap();

        assert_eq!(config.image_name, "rust:1.85");
        assert_eq!(config.docker_registry, "docker.io");
        assert!(config.platforms.is_empty());
        assert!(config.last_version.is_none());
        assert!(config.last_build_time.is_none());
        assert!(config.last_build_commit.is_none());
    }

    #[test]
    fn saves_config_as_json() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(CONFIG_FILE_NAME);
        let config = BuilderConfig {
            image_name: "rust:1.85".into(),
            platforms: vec!["linux/amd64".into(), "linux/arm64".into()],
            docker_registry: "docker.io".into(),
            last_version: Some("1.0.0".to_owned()),
            last_build_time: Some("2026-01-01T00:00:00Z".into()),
            last_build_commit: Some("abc1234".into()),
        };

        save_config(&path, &config).unwrap();

        let raw = fs::read_to_string(&path).unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&raw).unwrap(),
            json!({
                "image_name": "rust:1.85",
                "platforms": ["linux/amd64", "linux/arm64"],
                "docker_registry": "docker.io",
                "last_version": "1.0.0",
                "last_build_time": "2026-01-01T00:00:00Z",
                "last_build_commit": "abc1234",
            })
        );

        let loaded = load_config_from_file(&path).unwrap();
        assert_eq!(loaded.platforms, config.platforms);
        assert_eq!(loaded.docker_registry, config.docker_registry);
        assert_eq!(loaded.last_build_time, config.last_build_time);
        assert_eq!(loaded.last_build_commit, config.last_build_commit);
    }

    #[test]
    fn reports_only_the_custom_error_for_invalid_config() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(CONFIG_FILE_NAME);
        fs::write(&path, "{").unwrap();

        let error = load_config_from_file(&path).unwrap_err();

        assert_eq!(
            format!("{error:#}"),
            "Could not parse configuration. Run `smartbuilder configure` to fix your configuration."
        );
    }

    #[test]
    fn overwrites_existing_config() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(CONFIG_FILE_NAME);
        let original = r#"{"image_name":"keep-me","docker_registry":"docker.io"}"#;
        fs::write(&path, original).unwrap();
        let config = BuilderConfig {
            image_name: "replace-me".into(),
            platforms: vec!["linux/amd64".into()],
            docker_registry: "docker.io".into(),
            last_version: Some("1.0.0".to_owned()),
            last_build_time: None,
            last_build_commit: None,
        };

        save_config(&path, &config).unwrap();

        let saved = load_config_from_file(&path).unwrap();
        assert_eq!(saved.image_name, "replace-me");
        assert_eq!(saved.last_version.as_deref(), Some("1.0.0"));
    }
}
