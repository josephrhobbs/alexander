// Copyright (c) 2026- Joseph Hobbs
// License: MIT
//! Main executable for Alexander.

mod config;

use std::{env::home_dir, fs::read_to_string, path::PathBuf, process::exit};

use colored::*;

use openalex::{ApiKey, RequestBuilder};

use identifiers::AuthorIdentifier;

use config::Configuration;

fn read_config_or_exit() -> Configuration {
    let home = home_dir().unwrap_or_else(|| {
        println!(
            "{} could not find home directory",
            "[error]".bright_red().bold()
        );
        exit(1);
    });
    let filepath = home.join(".config").join("alexander").join("alex.toml");
    let config = read_to_string(&filepath).unwrap_or_else(|_| {
        println!(
            "{} could not read configuration file at {}",
            "[error]".bright_red().bold(),
            filepath.display()
        );
        exit(1);
    });

    toml::from_str(&config).unwrap_or_else(|_| {
        println!(
            "{} could not parse configuration file",
            "[error]".bright_red().bold()
        );
        exit(2);
    })
}

fn main() {
    let config: Configuration = read_config_or_exit();
}
