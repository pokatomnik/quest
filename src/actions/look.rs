use super::super::icons::icons::{GHOST, get_direction_icon_by_name, get_item_icon_by_name};
use std::error::Error;

struct PlaceInfo {
    dir_names: Vec<String>,
    file_names: Vec<String>,
    symlinks: Vec<String>,
}

fn list_dir(place: &str) -> Result<PlaceInfo, Box<dyn Error>> {
    let mut place_info = PlaceInfo {
        dir_names: Vec::new(),
        file_names: Vec::new(),
        symlinks: Vec::new(),
    };

    let result = std::fs::read_dir(place);
    if let Err(err) = result {
        return Err(err.into());
    }

    let entries = result.unwrap();
    for entry in entries {
        if entry.is_err() {
            continue;
        }
        let entry = entry.unwrap();
        let metadata = entry.metadata();
        if let Err(_) = metadata {
            continue;
        }
        let metadata = metadata.unwrap();
        if metadata.is_dir() {
            place_info
                .dir_names
                .push(entry.file_name().to_string_lossy().into_owned());
        } else if metadata.is_file() {
            place_info
                .file_names
                .push(entry.file_name().to_string_lossy().into_owned());
        } else if metadata.is_symlink() {
            place_info
                .symlinks
                .push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    place_info.dir_names.sort_by(|a, b| a.cmp(b));
    place_info.file_names.sort_by(|a, b| a.cmp(b));

    return Ok(place_info);
}

pub fn look() {
    let place = std::env::current_dir();
    if place.is_err() {
        println!("This place is cursed, go back!");
        return;
    }

    let place = place.unwrap().display().to_string();
    let items_around = list_dir(&place);
    if items_around.is_err() {
        println!("This place is cursed, go back!");
        return;
    }
    let items_around = items_around.unwrap();

    let is_empty = items_around.dir_names.len() == 0
        && items_around.file_names.len() == 0
        && items_around.symlinks.len() == 0;
    if is_empty {
        println!("You see the empty place. Nothing is here, nothing to take, nothing to do.");
        return;
    }

    println!("You look around {} and see:", place);

    if items_around.dir_names.len() > 0 {
        println!("Directions:");
        for dir_name in &items_around.dir_names {
            println!(
                "{}{}\t{}",
                " ".repeat(5),
                get_direction_icon_by_name(dir_name),
                dir_name
            );
        }
    }

    if items_around.file_names.len() > 0 {
        println!("Items:");
        for file_name in &items_around.file_names {
            println!(
                "{}{}\t{}",
                " ".repeat(5),
                get_item_icon_by_name(file_name),
                file_name
            );
        }
    }

    if items_around.symlinks.len() > 0 {
        println!("There are some ghosts around you:");
        for symlink in &items_around.symlinks {
            println!("{}{}\t{}", " ".repeat(5), GHOST, symlink);
        }
    }
}
