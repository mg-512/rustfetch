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
        Ok(uptime) => println!("Uptime: {} seconds", uptime),
        Err(error) => println!("Couldn't read uptime: {}", error),
    };

    match get_memory() {
        Ok(memory) => println!("Memory: {} MiB", memory),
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

    let uptime: Vec<&str> = contents.split_whitespace().collect();

    let uptime = uptime[0];

    Ok(uptime.to_string())
}

fn get_memory() -> Result<String, Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("/proc/meminfo")?;

    let total_memory = contents
        .lines()
        .next()
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap();
    let available_memory = contents
        .lines()
        .nth(2)
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap();

    let total_memory: usize = total_memory.parse()?;
    let available_memory: usize = available_memory.parse()?;

    let used_memory = total_memory - available_memory;

    let total_memory = (total_memory / 1024).to_string();
    let used_memory = (used_memory / 1024).to_string();

    let mut memory: String = String::new();

    memory.push_str(&used_memory);
    memory.push_str(" / ");
    memory.push_str(&total_memory);

    Ok(memory)
}

fn get_shell() -> Result<String, Box<dyn std::error::Error>> {
    let shell = env::var("SHELL")?;
    let shell = Path::new(&shell).file_name().ok_or("Invalid shell")?;

    let shell = shell.to_str().ok_or("Invalid UTF-8")?;

    Ok(shell.to_string())
}
