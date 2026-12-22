// Copyright (c) 2026- Joseph Hobbs
// License: MIT
//! Main executable for Alexander.

mod config;

use std::{env::home_dir, fs::read_to_string, process::exit, time::Duration};

use colored::*;

use indicatif::{MultiProgress, ProgressBar, ProgressStyle};

use tokio::task::JoinSet;

use identifiers::AuthorIdentifier;

use openalex::{RequestBuilder, Response};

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

#[tokio::main]
async fn main() {
    let config: Configuration = read_config_or_exit();

    let multi = MultiProgress::new();
    let style = ProgressStyle::default_spinner()
        .template("{spinner:.green} {msg}")
        .unwrap();
    let mut tasks = JoinSet::new();

    for author in &config.authors {
        let request = RequestBuilder::search()
            .with_api_key(config.api_key.clone())
            .filter_by_author(*author);

        let spinner = multi.add(ProgressBar::new_spinner());
        let author_str = <AuthorIdentifier as Into<String>>::into(*author);
        spinner.set_style(style.clone());
        spinner.set_message(format!(
            "{} updates for author {}",
            "fetching".bright_blue(),
            author_str
        ));
        spinner.enable_steady_tick(Duration::from_millis(100));

        tasks.spawn(async move {
            let result = request.request().await;
            match &result {
                Some(_) => spinner.finish_with_message(format!(
                    "{} fetched author {}",
                    "successfully".bright_green(),
                    author_str
                )),
                None => spinner.abandon_with_message(format!(
                    "{} to fetch author {}",
                    "failed".bright_red(),
                    author_str
                )),
            }
            result
        });
    }

    let mut all_results = 0;
    while let Some(result) = tasks.join_next().await {
        match result {
            Ok(Some(Response::WorkResults(r))) => all_results += r.len(),
            Ok(Some(_)) => (),
            Ok(None) => (),
            Err(_) => (),
        }
    }
    println!("fetched {} publications", all_results);
}
