use crate::state::state::State;

pub fn pick(item: String) {
    let place = std::env::current_dir();
    if place.is_err() {
        println!("This item is cursed, do not touch It!");
        return;
    }

    let place = place.unwrap();
    let item_path = place.join(&item).display().to_string();

    let target_info = std::fs::metadata(&item_path);
    if target_info.is_err() {
        println!("You try to pick up {}, but It does not exist!", item);
        return;
    }

    let mut state = State::load();
    state.hero.inventory_items.insert(item_path, item.clone());
    let result = state.save();
    if result.is_err() {
        println!("You have lost your backpack, so you cannot pick up this item");
        return;
    }
    let target_info = target_info.unwrap();

    if target_info.is_file() {
        println!("You picked up '{}'.", item);
        return;
    }

    if target_info.is_dir() {
        println!(
            "You somehow stuff an entire portal '{}' into your backpack. Nice job, wizard.",
            item
        );
        return;
    }

    if target_info.is_symlink() {
        println!(
            "You somehow stuff a ghost '{}' into your inventory. Sure, why not.",
            item
        );
        return;
    }
}
