use clap::{Subcommand, command};

use crate::cmd::inventory::InventoryAction;

#[derive(Subcommand, Debug, Clone)]
pub enum Commands {
    /// Inventory-related commands
    Inventory {
        #[command(subcommand)]
        action: InventoryAction,
    },

    /// Show who you are
    Whoami,

    /// Show where you are
    Whereami,

    /// Look around
    Look,

    /// Attack target
    Attack { target: String },
}
