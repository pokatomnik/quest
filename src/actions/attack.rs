use std::env;
use std::fs;
use std::path::PathBuf;

pub fn attack(target: String) {
    let current_dir = env::current_dir();
    if current_dir.is_err() {
        println!("You are in a cursed place. Go back now!");
        return;
    }
    let current_dir = current_dir.unwrap();
    let target_path = PathBuf::from(&current_dir).join(&target);
    let target_metadata = fs::metadata(&target_path);
    if target_metadata.is_err() {
        println!("{} cannot be attacked", target);
        return;
    }
    let target_metadata = target_metadata.unwrap();
    if target_metadata.is_file() {
        return attack_file(target, target_path);
    }
    if target_metadata.is_dir() {
        return attack_directory(target, target_path);
    }
    if target_metadata.is_symlink() {
        return attack_symlink(target, target_path);
    }
}

fn attack_file(target: String, path: PathBuf) {
    println!("You attack '{}' with your mighty keyboard! ⚔️", &target);
    let result = fs::remove_file(path);
    if result.is_err() {
        println!("{} is too powerful! Attack failed!", &target);
        return;
    }
    println!("You slayed the enemy!")
}

fn attack_directory(target: String, path: PathBuf) {
    println!("You try to block the '{}' passage...", &target);
    let result = fs::remove_dir(path);
    if result.is_err() {
        println!("You fail to block the '{}' passage!", &target);
        return;
    }
    println!("You successfully blocked the passage!");
}

fn attack_symlink(target: String, path: PathBuf) {
    println!("You attempt to exorcise the ghost '{}'...", &target);
    let result = fs::remove_file(path);
    if result.is_err() {
        println!("You fail to exorcise the ghost '{}'!", &target);
        return;
    }
    println!("You successfully exorcise the ghost '{}'", &target);
}
