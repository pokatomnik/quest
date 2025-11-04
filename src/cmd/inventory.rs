#[derive(clap::Subcommand, Clone, Debug)]
pub enum InventoryAction {
    Pick { filename: String },
    Drop { filename: String },
    Inspect,
}
