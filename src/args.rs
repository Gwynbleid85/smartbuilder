use clap::{Parser, Subcommand};

/// Smart utility to build and push docker images for multiple platforms.
/// Run `smartbuilder build` to start interactive build mode.
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Build and push Docker images interactively.
    Build,
    /// Configure the image, registry, and target platforms.
    Configure,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::error::ErrorKind;

    #[test]
    fn parses_build_subcommand() {
        let args = Args::try_parse_from(["smartbuilder", "build"]).unwrap();
        assert!(matches!(args.command, Command::Build));
    }

    #[test]
    fn parses_configure_subcommand() {
        let args = Args::try_parse_from(["smartbuilder", "configure"]).unwrap();
        assert!(matches!(args.command, Command::Configure));
    }

    #[test]
    fn missing_subcommand_shows_help() {
        let error = Args::try_parse_from(["smartbuilder"]).unwrap_err();
        assert_eq!(
            error.kind(),
            ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
        );
    }

    #[test]
    fn rejects_legacy_configure_flag() {
        for arguments in [
            vec!["smartbuilder", "--configure"],
            vec!["smartbuilder", "--configure", "build"],
        ] {
            let error = Args::try_parse_from(arguments).unwrap_err();
            assert_eq!(error.kind(), ErrorKind::UnknownArgument);
        }
    }

    #[test]
    fn preserves_help_and_version() {
        assert_eq!(
            Args::try_parse_from(["smartbuilder", "--help"])
                .unwrap_err()
                .kind(),
            ErrorKind::DisplayHelp
        );
        assert_eq!(
            Args::try_parse_from(["smartbuilder", "--version"])
                .unwrap_err()
                .kind(),
            ErrorKind::DisplayVersion
        );
    }
}
