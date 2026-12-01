use clap::Parser;

/// Smart utility to build and push docker images for multiple platforms.
/// Run `smartbuilder` to start interactive build mode.
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    /// Activate configuration mode
    #[arg(long)]
    pub configure: bool,
}
