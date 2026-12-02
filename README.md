<p align="center">
  <img src="docs/assets/logo.svg" width="112" height="112" alt="Mint-green crane lowering a block" />
</p>

<h1 align="center">smartbuilder</h1>

<p align="center"><strong>Build and push multi-platform Docker images with one command.</strong></p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-CLI-A74324?logo=rust&amp;logoColor=white" alt="Rust CLI" />
  <img src="https://img.shields.io/badge/Docker-Buildx-155F91?logo=docker&amp;logoColor=white" alt="Docker Buildx" />
  <img src="https://img.shields.io/badge/Platforms-AMD64%20%2B%20ARM64-23694E" alt="Platforms: AMD64 and ARM64" />
</p>

<p align="center">
  <a href="#installation">📦 Installation</a> ·
  <a href="#quickstart">🚀 Quickstart</a> ·
  <a href="#project-configuration">⚙️ Configuration</a>
</p>

---

Configure your image, registry, and target platforms once. After that, run `smartbuilder build` in your Git checkout and pick a version to build and push.

- 🧱 **Build for AMD64, ARM64, or both.** Choose `linux/amd64` and `linux/arm64` during setup.
- 📡 **Watch builds live.** The terminal shows the latest 10 lines and keeps them visible if Docker fails.
- 🏷️ **Know what you pushed.** smartbuilder saves the version, Git commit, and UTC timestamp after a successful push and offers to commit the updated config.

<a name="installation"></a>

## 📦 Installation

You’ll need a current [Rust toolchain](https://rustup.rs/) to install from source, plus [Docker with Buildx](https://docs.docker.com/reference/cli/docker/buildx/) to run builds. Your Buildx builder must support the platforms you select.

From the smartbuilder checkout:

```sh
cargo install --path . --locked
smartbuilder --help
```

If `smartbuilder` isn’t found after installation, make sure Cargo’s `bin` directory is on your `PATH`.

<a name="quickstart"></a>

## 🚀 Quickstart

### 🛠️ 1. Configure your project

Open a terminal in the **Git project you want to build**. It needs at least one commit and a `Dockerfile` at its root. Log in if your registry requires authentication, then run setup:

```sh
docker login ghcr.io    # Example: replace ghcr.io with your registry host
smartbuilder configure
```

| Setup prompt | Example |
| --- | --- |
| Image name (lowercase) | `your-org/my-app` |
| Target platforms | `linux/amd64`, `linux/arm64`, or both |
| Last built version | `0.0.0` if you haven’t published yet |
| Registry host (no `https://`) | `ghcr.io` |

### 🚢 2. Build and push

smartbuilder requires a **clean Git worktree** before it runs Docker. Use `git status --short` to check for staged, unstaged, or untracked changes. If setup left `builder_config.json` untracked, either commit it or add it to `.gitignore` and commit that change. Ignored files don’t block the build.

```sh
smartbuilder build
```

A subcommand is required. Running `smartbuilder` without one shows help; use `smartbuilder --help` to list commands.

At the version prompt, enter the tag you want to publish, such as `1.0.0`. With the example values above, Docker pushes `ghcr.io/your-org/my-app:1.0.0`.

### 📝 3. Decide whether to commit build metadata

After a successful push, smartbuilder saves the build metadata to `builder_config.json` and asks whether to commit the update. Choose **Yes** to make a local commit using your configured Git name and email. This does not push the Git commit to a remote. Choose **No** to keep the update on disk. If the config is tracked, commit or stash that change before your next build.

<a name="project-configuration"></a>

## ⚙️ Project configuration

`builder_config.json` lives at the root of the Git project. It stores the image name, registry, selected platforms, and last successful build details. Docker handles authentication separately; smartbuilder doesn’t store registry credentials in this file.

Run `smartbuilder configure` again to change those settings. It asks before replacing the existing file.

## 🧪 Development

```sh
cargo test --locked
```
