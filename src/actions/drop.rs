use std::path::PathBuf;

use crate::state::state::State;

pub fn drop(item: String) {
    let current_dir = std::env::current_dir();
    if current_dir.is_err() {
        println!("This place is cursed, go back!");
        return;
    }
    let current_dir = current_dir.unwrap();

    let mut state = State::load();
    let item_path = get_item_path(&item, &state.hero.inventory_items);
    if item_path.is_none() {
        println!("You do not have '{}'", item);
        return;
    }

    let item_path = item_path.unwrap();

    let item_path_metadata = std::fs::metadata(&item_path);
    if item_path_metadata.is_err() {
        println!("The item '{}' is stuck in your backpack", item);
        return;
    }
    let item_path_metadata = item_path_metadata.unwrap();

    let destination = PathBuf::from(&current_dir).join(&item);

    if item_path == destination.display().to_string() {
        state.hero.inventory_items.remove(&item_path);
        let _ = state.save();
        println!("Item '{}' successfully dropped here", item);
        return;
    }

    let move_result = if item_path_metadata.is_dir() {
        fs_extra::dir::move_dir(
            &item_path,
            destination,
            &fs_extra::dir::CopyOptions::new()
                .buffer_size(1024)
                .content_only(false)
                .copy_inside(true)
                .depth(0)
                .overwrite(true)
                .skip_exist(false),
        )
    } else {
        fs_extra::file::move_file(
            &item_path,
            destination,
            &fs_extra::file::CopyOptions::new()
                .buffer_size(1024)
                .overwrite(true)
                .skip_exist(false),
        )
    };
    if move_result.is_err() {
        println!("Failed to drop '{}' here", item);
        return;
    }

    state.hero.inventory_items.remove(&item_path);
    let _ = state.save();
    println!("Item '{}' successfully dropped here", item)
}

fn get_item_path(
    item: &String,
    inventory: &std::collections::HashMap<String, String>,
) -> Option<String> {
    for (path, name) in inventory {
        if name == item {
            return Some(path.clone());
        }
    }
    return None;
}
