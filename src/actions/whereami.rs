use crate::icons::icons::get_place_icon_by_name;
use std::env;

pub fn whereami() {
    let current_dir = env::current_dir()
        .map(|p| p.display().to_string())
        .unwrap_or("Unknown place".to_string());
    println!(
        "I am at {} {}.\nLook around!",
        current_dir,
        get_place_icon_by_name(&current_dir)
    );
}
