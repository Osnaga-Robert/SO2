use crate::{print, println};

pub fn process_command(input: &str) {
    let mut parts = input.trim().split_whitespace();

    if let Some(command) = parts.next() {
        match command {
            "help" => println!("Available commands: help, clear, echo, time"),
            "clear" => crate::vga_buffer::clear_screen(),
            "time" => {
                let now = crate::task::timer::get_ticks();
                println!("On for: {} seconds", now / 18);
            }
            "echo" => {
                let mut first = true;
                for word in parts {
                    if !first {
                        print!(" ");
                    }
                    print!("{}", word);
                    first = false;
                }
                println!();
            }
            _ => println!("Unknown command: {}", command),
        }
    }
}
