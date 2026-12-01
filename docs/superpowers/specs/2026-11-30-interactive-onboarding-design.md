# Interactive builder onboarding

On first run, users should be able to configure the builder without hand-writing JSON. `BuilderConfig::load` already finds the Git worktree root and calls `config::run_onboarding_flow` when `builder_config.json` is missing. Keep that entry point and leave loading behavior unchanged for existing files, except for the new optional-on-read field.

## Approaches

- A numbered menu would avoid dependencies but require users to type and parse a comma-separated list of choices.
- Interactive checkboxes use a terminal prompt library to handle keyboard navigation, validation, and cancellation. The user chose this approach. Use a text prompt from the same library for the image name.

## Design

1. Ask for the Docker image name. Trim whitespace and reject blank input.
2. Show unchecked boxes for `linux/amd64` and `linux/arm64`. Users can toggle either or both with Space and submit with Enter. Require at least one selection.
3. Build a `BuilderConfig` from the answers and save pretty-printed JSON to `builder_config.json` at the worktree root. Create the file exclusively so a concurrent run cannot overwrite an existing file. Return the config after the write succeeds. Cancellation or input failure before saving leaves the file untouched.

New files store the image name and selected platforms, for example `{"image_name":"rust:1.85","platforms":["linux/amd64","linux/arm64"]}`. Deserialize older files without `platforms` as an empty list, meaning no explicit platform selection. Keep prompt collection separate from JSON persistence so future fields can add prompts without changing when or how the file is saved. The existing Docker command is out of scope; this change records choices but does not build images or pass Docker platform flags.

Verify config serialization and compatibility with old files, exclusive creation, and the checkbox flow and cancellation in a terminal.
