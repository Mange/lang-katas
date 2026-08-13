//! This is a quick and dirty test harness for the LRU Cache implementation. See `/lru/README.md`
//! for details.

use std::{
    io::{BufRead, BufReader},
    str::FromStr,
};

use lru::LRUCache;

#[derive(Debug)]
enum Command {
    Clear,
    Size,
    Dump,
    Mru,
    Lru,
    Get(String),
    Exists(String),
    Peek(String),
    Remove(String),
    Set(String, String),
}

struct Daemon {
    cache: LRUCache<String, String>,
}

struct Options {
    capacity: usize,
}

fn main() -> Result<(), String> {
    let options = parse_args();
    let mut daemon = Daemon::new(options.capacity);

    let stdin = std::io::stdin();
    let reader = BufReader::new(stdin.lock());
    for line in reader.lines() {
        let command = line
            .map_err(|err| format!("Failed to parse input as utf-8: {err}"))?
            .parse()?;
        daemon.dispatch_command(command).map(|response| {
            println!("{}", response);
        })?;
    }

    Ok(())
}

fn parse_args() -> Options {
    let mut args = std::env::args().skip(1);
    let mut capacity = 20;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--capacity" => {
                if let Some(capacity_str) = args.next() {
                    if let Ok(value) = capacity_str.parse::<usize>() {
                        capacity = value;
                    } else {
                        eprintln!("Invalid capacity value: {}", capacity_str);
                        std::process::exit(1);
                    }
                } else {
                    eprintln!("Missing value for --capacity");
                    std::process::exit(1);
                }
            }
            other => {
                eprintln!("Unknown argument: {}", other);
                std::process::exit(1);
            }
        }
    }

    Options { capacity }
}

impl Daemon {
    fn new(capacity: usize) -> Self {
        Daemon {
            cache: LRUCache::new(capacity),
        }
    }

    fn dispatch_command(&mut self, command: Command) -> Result<String, String> {
        fn format_single_value_response(value: Option<&String>) -> String {
            match value {
                Some(v) => format!("OK {}", v),
                None => "NOTHING".to_string(),
            }
        }

        match command {
            Command::Clear => {
                let size = self.cache.size();
                self.cache.clear();
                Ok(size.to_string())
            }
            Command::Set(key, value) => {
                self.cache.set(key, value);
                Ok("OK".to_string())
            }
            Command::Get(key) => Ok(format_single_value_response(self.cache.get(&key))),
            Command::Size => Ok(self.cache.size().to_string()),
            Command::Mru => Ok(format_single_value_response(
                self.cache.mru().map(|entry| entry.key),
            )),
            Command::Lru => Ok(format_single_value_response(
                self.cache.lru().map(|entry| entry.key),
            )),
            Command::Exists(key) => {
                if self.cache.contains(&key) {
                    Ok("YES".to_string())
                } else {
                    Ok("NO".to_string())
                }
            }
            Command::Peek(key) => Ok(format_single_value_response(self.cache.peek(&key))),
            Command::Remove(key) => {
                if self.cache.remove(&key).is_some() {
                    Ok("OK".to_string())
                } else {
                    Ok("NOTHING".to_string())
                }
            }
            Command::Dump => {
                let mut values = Vec::with_capacity(self.cache.size() * 2 + 1);
                values.push(self.cache.size().to_string());

                for entry in self.cache.iter_mru() {
                    values.push(entry.key.to_string());
                    values.push(entry.value.to_string());
                }

                Ok(values.join(" "))
            }
        }
    }
}

impl FromStr for Command {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let words = s.split_whitespace().collect::<Vec<&str>>();
        match words[0] {
            "CLEAR" => Ok(Command::Clear),
            "SIZE" => Ok(Command::Size),
            "DUMP" => Ok(Command::Dump),
            "MRU" => Ok(Command::Mru),
            "LRU" => Ok(Command::Lru),
            "GET" => {
                if words.len() == 2 {
                    Ok(Command::Get(words[1].to_string()))
                } else {
                    Err("GET command requires 1 arg".into())
                }
            }
            "EXISTS" => {
                if words.len() == 2 {
                    Ok(Command::Exists(words[1].to_string()))
                } else {
                    Err("EXISTS command requires 1 arg".into())
                }
            }
            "PEEK" => {
                if words.len() == 2 {
                    Ok(Command::Peek(words[1].to_string()))
                } else {
                    Err("PEEK command requires 1 arg".into())
                }
            }
            "REMOVE" => {
                if words.len() == 2 {
                    Ok(Command::Remove(words[1].to_string()))
                } else {
                    Err("REMOVE command requires 1 arg".into())
                }
            }
            "SET" => {
                if words.len() == 3 {
                    Ok(Command::Set(words[1].to_string(), words[2].to_string()))
                } else {
                    Err("SET command requires 2 args".into())
                }
            }
            other => Err(format!("Unknown command: {}", other)),
        }
    }
}
