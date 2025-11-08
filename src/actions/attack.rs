use std::env;
use std::fs;
use std::io::Write;
use std::path::PathBuf;

use crate::state::state::State;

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

    let mut remove_result: Option<()> = None;

    if target_metadata.is_file() {
        remove_result = attack_file(target, &target_path).ok();
    } else if target_metadata.is_dir() {
        remove_result = attack_directory(target, &target_path).ok();
    } else if target_metadata.is_symlink() {
        remove_result = attack_symlink(target, &target_path).ok();
    }

    if remove_result.is_none() {
        return;
    }

    let mut state = State::load();
    state
        .hero
        .inventory_items
        .remove(&target_path.display().to_string());
    let _ = state.save();
}

fn attack_file(target: String, path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    let user_sure = confirm(&format!("Are you sure you want attack '{}'?", &target));
    if !user_sure {
        println!("Attack cancelled!");
        return Ok(());
    }
    println!("You attack '{}' with your mighty keyboard! ⚔️", &target);
    let result = fs::remove_file(path);
    if result.is_err() {
        println!("{} is too powerful! Attack failed!", &target);
        return Err(Box::new(result.unwrap_err()));
    }
    println!("You slayed the enemy!");
    return Ok(());
}

fn attack_directory(target: String, path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    let user_sure = confirm(&format!(
        "Are you sure you want to block ths '{}' passage?",
        &target
    ));
    if !user_sure {
        println!("Block cancelled!");
        return Ok(());
    }
    println!("You try to block the '{}' passage...", &target);
    let result = fs::remove_dir_all(path);
    if result.is_err() {
        println!("You fail to block the '{}' passage!", &target);
        return Err(Box::new(result.unwrap_err()));
    }
    println!("You successfully blocked the passage!");
    return Ok(());
}

fn attack_symlink(target: String, path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    let user_sure = confirm(&format!(
        "Are you sure you want to exorcise this '{}' ghost?",
        &target
    ));
    if !user_sure {
        println!("Exorcism cancelled!");
        return Ok(());
    }
    println!("You attempt to exorcise the ghost '{}'...", &target);
    let result = fs::remove_file(path);
    if result.is_err() {
        println!("You fail to exorcise the ghost '{}'!", &target);
        return Err(Box::new(result.unwrap_err()));
    }
    println!("You successfully exorcise the ghost '{}'", &target);
    return Ok(());
}

fn confirm(request: &str) -> bool {
    print!("{} (y/N): ", request);
    std::io::stdout().flush().unwrap();
    let mut response: String = String::new();
    let result = std::io::stdin().read_line(&mut response);
    return match result {
        Ok(_) => match response.trim().to_lowercase().as_str() {
            "y" | "yes" | "da" => true,
            _ => false,
        },
        Err(_) => false,
    };
}
