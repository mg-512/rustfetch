use std::env;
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
    let username = env::var("USER")?;

    Ok(username)
}

fn get_os_name() -> Result<String, Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("/etc/os-release")?;

    let os_name = contents
        .lines()
        .find_map(|line| line.strip_prefix("PRETTY_NAME="))
        .ok_or("PRETTY_NAME not found")?;

    Ok(os_name.trim_matches('"').to_string())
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
    let contents = fs::read_to_string("/proc/meminfo")?;

    let total_memory = contents
        .lines()
        .find_map(|line| line.strip_prefix("MemTotal:"))
        .ok_or("MemTotal not found")?;

    let total_memory = total_memory
        .strip_suffix(" kB")
        .ok_or("Invalid MemTotal format in /proc/meminfo")?
        .trim();

    let available_memory = contents
        .lines()
        .find_map(|line| line.strip_prefix("MemAvailable:"))
        .ok_or("MemAvailable not found")?;

    let available_memory = available_memory
        .strip_suffix(" kB")
        .ok_or("Invalid MemAvailable format in /proc/meminfo")?
        .trim();

    let total_memory: u64 = total_memory.parse()?;
    let available_memory: u64 = available_memory.parse()?;

    let used_memory = total_memory - available_memory;

    let total_memory = (total_memory / 1024).to_string();
    let used_memory = (used_memory / 1024).to_string();

    Ok(format!("{} MiB / {} MiB", used_memory, total_memory))
}

fn get_shell() -> Result<String, Box<dyn std::error::Error>> {
    let shell = env::var("SHELL")?;
    let shell = Path::new(&shell).file_name().ok_or("Invalid shell")?;

    let shell = shell.to_str().ok_or("Invalid UTF-8")?;

    Ok(shell.to_string())
}
