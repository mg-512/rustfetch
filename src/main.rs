use std::fs;
use std::env;
use std::path::Path;

fn main() {
    match get_name() {
        Ok(name) => println!("Name: {}", name),
        Err(error) => println!("Couldn't read OS name: {}", error)
    };

    match get_uptime() {
        Ok(uptime) => println!("Uptime: {} seconds", uptime),
        Err(error) => println!("Couldn't read uptime: {}", error)
    };

    match get_memory() {
        Ok(memory) => println!("Memory: {}", memory),
        Err(error) => println!("Couldn't read memory: {}", error)
    };

    match get_shell() {
        Ok(shell) => println!("Shell: {}", shell),
        Err(error) => println!("Couldn't read shell: {}", error)
    };
}

fn get_name() -> Result<String, Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("/etc/os-release")?;

    let os_name = contents.lines().nth(1);
    if os_name.is_none() {
        println!("Emtpy file was read");
    }

    Ok(os_name
        .unwrap()
        .split_once("=")
        .unwrap()
        .1
        .trim_matches('"')
        .to_string())
}

fn get_uptime() -> Result<String, Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("/proc/uptime")?;

    let uptime: Vec<&str> = contents.split_whitespace().collect();

    let uptime = uptime[0];

    Ok(uptime.to_string())
}

fn get_memory() -> Result<String, Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("/proc/meminfo")?;

    let total_memory = contents.lines().next().unwrap().split_whitespace().nth(1).unwrap();
    let used_memory = contents.lines().nth(1).unwrap().split_whitespace().nth(1).unwrap();

    let mut memory = total_memory.to_string(); 
    memory.push_str(" / ");
    memory.push_str(used_memory);

    Ok(memory)
}

fn get_shell() -> Result<String, Box<dyn std::error::Error>> {
    let shell = env::var("SHELL")?;
    let shell = Path::new(&shell).file_name().ok_or("Invalid shell")?;

    let shell = shell.to_str().ok_or("Invalid UTF-8")?;

    Ok(shell.to_string())
}
