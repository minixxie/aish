use std::env;
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::process::Command;

use serde::Deserialize;

const DEFAULT_SYSTEM_PROMPT: &str = "You are a Linux command assistant. Respond with ONLY the raw Linux command that best matches the user's request. No explanation, no markdown, no backticks, no surrounding text.";

#[derive(Debug, Deserialize)]
struct YamlConfig {
    url: String,
    model: String,
    #[serde(alias = "systemPrompt", default)]
    system_prompt: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: Message,
}

#[derive(Debug, Deserialize)]
struct Message {
    content: String,
}

enum Config {
    Enabled { url: String, model: String, system_prompt: String },
    Disabled,
}

fn load_config() -> Config {
    let path = match env::var("CONFIG") {
        Ok(s) if !s.is_empty() => s,
        _ => {
            if Path::new("./aish.yaml").exists() {
                "./aish.yaml".to_string()
            } else {
                "/etc/aish.yaml".to_string()
            }
        }
    };

    let content = match fs::read_to_string(&path) {
        Ok(c) => c,
        Err(_) => {
            eprintln!("warning: no config found, AI disabled");
            return Config::Disabled;
        }
    };

    let cfg: YamlConfig = match serde_yaml::from_str(&content) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("warning: failed to parse config ({e}), AI disabled");
            return Config::Disabled;
        }
    };

    Config::Enabled {
        url: cfg.url,
        model: cfg.model,
        system_prompt: cfg.system_prompt.unwrap_or_else(|| DEFAULT_SYSTEM_PROMPT.to_string()),
    }
}

fn ask_ai(url: &str, model: &str, system_prompt: &str, input: &str) -> Result<String, String> {
    let endpoint = format!("{}/chat/completions", url.trim_end_matches('/'));

    let body = serde_json::json!({
        "model": model,
        "messages": [
            {
                "role": "system",
                "content": system_prompt
            },
            {
                "role": "user",
                "content": input
            }
        ]
    });

    let client = reqwest::blocking::Client::new();
    let resp = client
        .post(&endpoint)
        .json(&body)
        .send()
        .map_err(|e| format!("request failed: {e}"))?;

    let chat: ChatResponse = resp
        .json()
        .map_err(|e| format!("parse failed: {e}"))?;

    let cmd = chat
        .choices
        .into_iter()
        .next()
        .map(|c| c.message.content)
        .unwrap_or_default();

    Ok(cmd.trim().to_string())
}

fn prompt() -> String {
    let user = env::var("USER").unwrap_or_else(|_| "user".to_string());
    let host = env::var("HOSTNAME").unwrap_or_else(|_| "host".to_string());
    let home = env::var("HOME").unwrap_or_default();
    let cwd = env::current_dir()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "?".to_string());
    let dir = if !home.is_empty() && cwd.starts_with(&home) {
        cwd.replacen(&home, "~", 1)
    } else {
        cwd
    };
    format!("{user}@{host}:{dir}$ ")
}

fn main() {
    let cfg = load_config();

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut input = String::new();

    loop {
        print!("{}", prompt());
        stdout.flush().unwrap();
        input.clear();
        if stdin.lock().read_line(&mut input).unwrap() == 0 {
            break;
        }
        let trimmed = input.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed == "exit" {
            break;
        }

        let cmd = match &cfg {
            Config::Enabled { url, model, system_prompt } => match ask_ai(url, model, system_prompt, trimmed) {
                Ok(c) => {
                    println!("  -> {c}");
                    c
                }
                Err(e) => {
                    eprintln!("ai error: {e}");
                    continue;
                }
            },
            Config::Disabled => trimmed.to_string(),
        };

        let status = Command::new("sh").arg("-c").arg(&cmd).status();
        match status {
            Ok(s) if !s.success() => eprintln!("exit code: {}", s.code().unwrap_or(-1)),
            Err(e) => eprintln!("error: {e}"),
            _ => {}
        }
    }
}
