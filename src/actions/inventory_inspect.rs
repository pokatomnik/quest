use crate::state::state::State;

pub fn inventory_inspect() {
    let state = State::load();
    if state.hero.inventory_items.is_empty() {
        println!("You have no items in your backpack");
        return;
    }

    println!("You have the following items in your backpack:");
    for (source_path, item) in &state.hero.inventory_items {
        println!(" - {} ({})", item, source_path);
    }
}
