use std::env;
use sysinfo::System;
use std::fs;
use std::path::Path;

fn main() {
    match get_username() {
        Ok(username) => println!("Username: {}", username),
        Err(error) => println!("Couldn't read username: {}", error),
    };

    match get_os_name() {
        Ok(os_name) => println!("OS name: {}", os_name),
        Err(error) => println!("Couldn't read OS name: {}", error),
    };

    match get_uptime() {
        Ok(uptime) => println!("Uptime: {}", uptime),
        Err(error) => println!("Couldn't read uptime: {}", error),
    };

    match get_memory() {
        Ok(memory) => println!("Memory: {}", memory),
        Err(error) => println!("Couldn't read memory: {}", error),
    };

    match get_shell() {
        Ok(shell) => println!("Shell: {}", shell),
        Err(error) => println!("Couldn't read shell: {}", error),
    };
}

fn get_username() -> Result<String, Box<dyn std::error::Error>> {
    let username = whoami::username()?;

    Ok(username)
}

fn get_os_name() -> Result<String, Box<dyn std::error::Error>> {
    let os_name = whoami::distro()?;

    Ok(os_name)
}

fn get_uptime() -> Result<String, Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("/proc/uptime")?;

    let uptime = contents
        .split_whitespace()
        .next()
        .ok_or("Invalid uptime format in /proc/uptime")?;
    let uptime: f64 = uptime.parse()?;
    let uptime: u64 = uptime.round() as u64;

    let hours = uptime / 3600;
    let minutes = (uptime % 3600) / 60;
    let seconds = uptime % 60;

    Ok(format!(
        "{} hours, {} minutes and {} seconds",
        hours, minutes, seconds
    ))
}

fn get_memory() -> Result<String, Box<dyn std::error::Error>> {
    let mut sys = System::new()?;
    sys.refresh_memory();

    let used_memory = sys.used_memory() / 1024 / 1024;
    let total_memory = sys.total_memory() / 1024 / 1024;

    Ok(format!("{} MiB / {} MiB", used_memory, total_memory))
}

fn get_shell() -> Result<String, Box<dyn std::error::Error>> {
    let shell = env::var("SHELL")?;
    let shell = Path::new(&shell).file_name().ok_or("Invalid shell")?;

    let shell = shell.to_str().ok_or("Invalid UTF-8")?;

    Ok(shell.to_string())
}
