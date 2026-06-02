use std::io::{self, BufRead, Write};
use std::process::Command;

fn main() {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut input = String::new();

    loop {
        print!("$ ");
        stdout.flush().unwrap();
        input.clear();
        if stdin.lock().read_line(&mut input).unwrap() == 0 {
            break;
        }
        let args: Vec<&str> = input.trim().split_whitespace().collect();
        if args.is_empty() {
            continue;
        }
        if args[0] == "exit" {
            break;
        }
        let status = Command::new("sh")
            .arg("-c")
            .arg(input.trim())
            .status();
        match status {
            Ok(s) if !s.success() => eprintln!("exit code: {}", s.code().unwrap_or(-1)),
            Err(e) => eprintln!("error: {e}"),
            _ => {}
        }
    }
}
