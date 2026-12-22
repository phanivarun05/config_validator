use std::collections::HashMap;
use std::fmt;
//use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    Missing(String),
    OutOfRange {
        key: String,
        value: i32,
        min: i32,
        max: i32,
    },
    Parse(std::num::ParseIntError),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ConfigError::Missing(m) => write!(f, "Missing configs: {m}"),
            ConfigError::OutOfRange {
                key: k,
                value: v,
                min,
                max,
            } => write!(
                f,
                "The config {k} with value {v} is out of range consider {min} < value <= {max}"
            ),
            ConfigError::Parse(e) => write!(f, "Error parsing the config: {e}"),
        }
    }
}

impl std::error::Error for ConfigError {}

impl From<std::num::ParseIntError> for ConfigError {
    fn from(value: std::num::ParseIntError) -> Self {
        ConfigError::Parse(value)
    }
}

trait Rule {
    fn name(&self) -> String;
    fn check(&self, cfg: &HashMap<String, String>) -> Result<(), ConfigError>;
}

struct Required(String);

impl Rule for Required {
    fn name(&self) -> String {
        self.0.clone()
    }

    fn check(&self, cfg: &HashMap<String, String>) -> Result<(), ConfigError> {
        match cfg.contains_key(&self.0) {
            true => Ok(()),
            false => Err(ConfigError::Missing(self.0.clone())),
        }
    }
}

struct IntRange {
    key: String,
    min: i32,
    max: i32,
}

impl Rule for IntRange {
    fn name(&self) -> String {
        self.key.clone()
    }

    fn check(&self, cfg: &HashMap<String, String>) -> Result<(), ConfigError> {
        let k_value = cfg
            .get(&self.key)
            .ok_or(ConfigError::Missing(self.key.clone()))?;

        let val = k_value.parse::<i32>()?;
        if (self.min..=self.max).contains(&val) {
            Ok(())
        } else {
            Err(ConfigError::OutOfRange {
                key: self.key.clone(),
                value: val,
                min: self.min,
                max: self.max,
            })
        }
    }
}

fn run_rule<R: Rule + ?Sized>(rule: &R, cfg: &HashMap<String, String>) -> bool {
    match rule.check(cfg) {
        Ok(()) => {
            println!("PASS: {}", rule.name());
            true
        }
        Err(e) => {
            println!("FAIL: {}, error: {}", rule.name(), e);
            false
        }
    }
}

fn main() {
    let mut config = HashMap::new();
    let text = "name=server1\nport=8080\nretries=abc\ntimeout=500\n";
    for line in text.lines() {
        if let Some((k, v)) = line.split_once('=') {
            config.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    let rules: Vec<Box<dyn Rule>> = vec![
        Box::new(Required(String::from("name"))),
        Box::new(Required(String::from("host"))),
        Box::new(IntRange {
            key: String::from("port"),
            min: 1,
            max: 65535,
        }),
        Box::new(IntRange {
            key: String::from("retries"),
            min: 0,
            max: 10,
        }),
        Box::new(IntRange {
            key: String::from("timeout"),
            min: 1,
            max: 300,
        }),
    ];

    let mut failures = 0;
    for rule in &rules {
        if !run_rule(rule.as_ref(), &config) {
            failures += 1;
        }
    }
    if failures > 0 {
        eprintln!("Validation failed: {failures} rule(s) failed.");
        std::process::exit(1);
    }
}
