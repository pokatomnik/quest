mod actions;
mod cmd;
mod icons;

use clap::Parser;
use cmd::cli::Cli;

use crate::cmd::commands::Commands;

fn main() {
    let cmd = Cli::parse();
    match cmd.command {
        Commands::Whoami => actions::whoami::whoami(),
        Commands::Whereami => actions::whereami::whereami(),
        Commands::Look => actions::look::look(),
        _ => println!("Unknown command"),
    }
}
