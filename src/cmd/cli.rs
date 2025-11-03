use super::commands::Commands;
use clap::Parser;

#[derive(Parser)]
#[command(name = "quest", about = "Text adventure in your filesystem")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}
