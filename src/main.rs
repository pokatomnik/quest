mod actions;
mod cmd;
mod icons;
mod state;

use clap::Parser;
use cmd::cli::Cli;

use crate::cmd::{commands::Commands, inventory::InventoryAction};

fn main() {
    let cmd = Cli::parse();
    match cmd.command {
        Commands::Whoami => actions::whoami::whoami(),
        Commands::Whereami => actions::whereami::whereami(),
        Commands::Look => actions::look::look(),
        Commands::Attack { target } => actions::attack::attack(target),
        Commands::Inventory { action } => match action {
            InventoryAction::Pick { filename } => actions::pick::pick(filename),
            InventoryAction::Inspect => actions::inventory_inspect::inventory_inspect(),
            InventoryAction::Drop { filename } => actions::drop::drop(filename),
        },
    }
}
