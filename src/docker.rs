use anyhow::{Context, Result, bail};
use std::{
    collections::VecDeque,
    fmt::Write as _,
    io::{self, BufRead, BufReader, IsTerminal},
    path::Path,
    process::Command,
};

use crate::config::BuilderConfig;

pub(crate) fn run_build_and_push_job(
    new_tag: &str,
    repo_root_path: &Path,
    config: &BuilderConfig,
) -> Result<()> {
    let full_image_name: String = format!(
        "{}/{}:{}",
        config.docker_registry, config.image_name, new_tag
    );
    let mut command = Command::new("docker");
    command
        .args(["buildx", "build", "--progress=plain"])
        .arg("--platform")
        .arg(config.platforms.join(","))
        .arg("-t")
        .arg(&full_image_name)
        .arg("--push")
        .arg(repo_root_path);

    if !io::stderr().is_terminal() {
        let status = command.status().context("Could not run Docker")?;
        if !status.success() {
            bail!("Docker build failed: {status}");
        }
        return Ok(());
    }

    let (reader, writer) = io::pipe().context("Could not open the Docker output pipe")?;
    command.stdout(writer.try_clone()?).stderr(writer);
    let mut child = command.spawn().context("Could not start Docker")?;
    drop(command); // Close the parent's pipe writers so the reader can reach EOF.

    let spinner = cliclack::spinner();
    let terminal = console::Term::stderr();
    spinner.start(format_docker_preview("", terminal.size().1.into()));
    let tail = stream_docker_tail(
        BufReader::new(reader),
        console::colors_enabled_stderr(),
        |preview| spinner.set_message(format_docker_preview(preview, terminal.size().1.into())),
    );

    if tail.is_err() {
        let _ = child.kill();
    }
    let status = child.wait().context("Could not wait for Docker");
    spinner.clear();

    let tail = tail.context("Could not read Docker output")?;
    let status = status?;
    if !status.success() {
        bail!("Docker build failed: {status}\n{tail}");
    }

    Ok(())
}

fn format_docker_preview(preview: &str, terminal_width: usize) -> String {
    let rail = console::Emoji("│", "|");
    // Leave room for the spinner or rail prefix and avoid the last column.
    let text_width = terminal_width.saturating_sub(4);
    let mut message =
        console::truncate_str("Building and pushing Docker image…", text_width, "…").into_owned();

    if !preview.is_empty() {
        for line in preview.split('\n') {
            let line = line.replace('\t', "    ").replace('\r', "");
            let line = console::truncate_str(&line, text_width, "…");
            let _ = write!(message, "\n{rail}  {line}");
        }
    }

    message
}

fn sanitize_docker_line(line: &str, preserve_colors: bool) -> String {
    const RESET: &str = "\x1b[0m";
    let mut sanitized = String::with_capacity(line.len());
    let mut styled = false;

    for (part, is_ansi) in console::AnsiCodeIterator::new(line) {
        if !is_ansi {
            sanitized.extend(part.chars().filter(|&ch| ch == '\t' || !ch.is_control()));
        } else if preserve_colors
            && part
                .strip_prefix("\x1b[")
                .and_then(|code| code.strip_suffix('m'))
                .is_some_and(|params| {
                    params
                        .bytes()
                        .all(|byte| byte.is_ascii_digit() || matches!(byte, b';' | b':'))
                })
        {
            // Keep SGR colors and styles, but not cursor or screen controls.
            sanitized.push_str(part);
            styled = true;
        }
    }

    if styled && !sanitized.ends_with(RESET) {
        sanitized.push_str(RESET);
    }
    sanitized
}

fn stream_docker_tail(
    reader: impl BufRead,
    preserve_colors: bool,
    mut on_preview: impl FnMut(&str),
) -> io::Result<String> {
    const PREVIEW_LINES: usize = 10;
    let mut lines = VecDeque::with_capacity(PREVIEW_LINES);
    let mut preview = String::new();

    for line in reader.split(b'\n') {
        let line = line?;
        let line = String::from_utf8_lossy(&line);
        let line = sanitize_docker_line(&line, preserve_colors);
        if lines.len() == PREVIEW_LINES {
            lines.pop_front();
        }
        lines.push_back(line);
        preview = lines.make_contiguous().join("\n");
        on_preview(&preview);
    }

    Ok(preview)
}

#[cfg(test)]
mod tests {
    use super::{format_docker_preview, stream_docker_tail};

    #[test]
    fn formats_preview_with_a_rail_and_fits_the_terminal() {
        let preview = format_docker_preview("short\n\na long build output line", 14);
        let rail = console::Emoji("│", "|");

        assert_eq!(
            preview.lines().skip(1).collect::<Vec<_>>(),
            [
                format!("{rail}  short"),
                format!("{rail}  "),
                format!("{rail}  a long bu…"),
            ]
        );
        assert!(console::measure_text_width(preview.lines().next().unwrap()) <= 10);
    }

    #[test]
    fn preserves_docker_colors_without_forwarding_cursor_controls() {
        let output = b"\x1b[2J\x1b[31mDocker error\nnext line\n";
        let mut preview = String::new();
        let tail =
            stream_docker_tail(&output[..], true, |lines| preview = lines.to_owned()).unwrap();

        assert_eq!(tail, "\x1b[31mDocker error\x1b[0m\nnext line");
        assert_eq!(preview, tail);
        assert!(format_docker_preview(&preview, 14).contains("\x1b[31mDocker er…\x1b[0m"));
        assert_eq!(
            stream_docker_tail(&output[..], false, |_| {}).unwrap(),
            "Docker error\nnext line"
        );
    }

    #[test]
    fn previews_only_the_last_ten_lines() {
        let output = (1..=12)
            .map(|i| format!("line {i}\r\n"))
            .collect::<String>();
        let mut previews = Vec::new();

        let tail = stream_docker_tail(output.as_bytes(), false, |preview| {
            previews.push(preview.to_owned());
        })
        .unwrap();

        assert_eq!(previews.len(), 12);
        assert_eq!(previews[0], "line 1");
        assert_eq!(previews[10].lines().next(), Some("line 2"));
        assert_eq!(tail.lines().count(), 10);
        assert_eq!(tail.lines().next(), Some("line 3"));
        assert_eq!(tail.lines().last(), Some("line 12"));
        assert_eq!(previews[11], tail);
    }
}
