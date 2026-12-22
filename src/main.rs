// Copyright (c) 2026- Joseph Hobbs
// License: MIT
//! Main executable for Alexander.

mod config;

use std::{
    env::{args, home_dir},
    fs::{File, read_to_string, rename},
    path::PathBuf,
    process::exit,
    time::Duration,
};

use colored::*;

use comfy_table::{Attribute, Cell, Color, Row, Table};

use indicatif::{MultiProgress, ProgressBar, ProgressStyle};

use rand::prelude::*;

use tokio::task::JoinSet;

use entities::{AuthorPosition, Work};

use identifiers::AuthorIdentifier;

use openalex::{RequestBuilder, Response};

use config::Configuration;

/// Publications index.
const PUBLICATIONS_JSON: &str = "publications.json";

/// Temporary publications index (supporting atomic indexing).
const PUBLICATIONS_JSON_TMP: &str = "publications.json.tmp";

fn read_config_or_exit() -> (Configuration, PathBuf) {
    let home = home_dir().unwrap_or_else(|| {
        println!(
            "{} could not find home directory",
            "[error]".bright_red().bold()
        );
        exit(1);
    });
    let alex_dir = home.join(".config").join("alexander");
    let filepath = alex_dir.join("alex.toml");
    let config = read_to_string(&filepath).unwrap_or_else(|_| {
        println!(
            "{} could not read configuration file at {}",
            "[error]".bright_red().bold(),
            filepath.display()
        );
        exit(1);
    });

    (
        toml::from_str(&config).unwrap_or_else(|_| {
            println!(
                "{} could not parse configuration file",
                "[error]".bright_red().bold()
            );
            exit(2);
        }),
        alex_dir,
    )
}

/// Refresh the publications index.
async fn refresh(config: Configuration, alex_dir: PathBuf) {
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

    let mut all_results = Vec::new();
    while let Some(result) = tasks.join_next().await {
        match result {
            Ok(Some(Response::WorkResults(r))) => all_results.extend(r),
            Ok(Some(_)) => (),
            Ok(None) => (),
            Err(_) => (),
        }
    }
    println!("fetched {} publications", all_results.len());
    let response = Response::WorkResults(all_results);

    let file = File::create(alex_dir.join(PUBLICATIONS_JSON_TMP)).unwrap();
    serde_json::to_writer_pretty(file, &response).unwrap();
    rename(
        alex_dir.join(PUBLICATIONS_JSON_TMP),
        alex_dir.join(PUBLICATIONS_JSON),
    )
    .unwrap();
}

fn pretty_print(work: Work) {
    let mut table = Table::new();
    table.set_header(vec!["Attribute", "Value"]);

    // Format identifier as URL
    table.add_row(vec![
        "OpenAlex",
        &serde_json::to_string(&work.id).unwrap().trim_matches('"'),
    ]);

    // Color title
    if let Some(name) = work.title {
        table.add_row(Row::from(vec![
            Cell::new("Title")
                .fg(Color::Green)
                .add_attribute(Attribute::Bold),
            Cell::new(name)
                .fg(Color::Green)
                .add_attribute(Attribute::Bold),
        ]));
    }

    if let Some(authorships) = work.authorships {
        for authorship in authorships {
            let author = format!(
                "{} // {}",
                authorship.author.display_name,
                if let Some(i) = authorship.institutions {
                    if let Some(inst) = i.iter().next() {
                        if let Some(ref d) = inst.display_name {
                            d.clone()
                        } else {
                            "unknown".to_string()
                        }
                    } else {
                        "unaffiliated".to_string()
                    }
                } else {
                    "unaffiliated".to_string()
                },
            );
            let row = if authorship.author_position == AuthorPosition::First {
                Row::from(vec![
                    Cell::new("Author").add_attribute(Attribute::Bold),
                    Cell::new(&author).add_attribute(Attribute::Bold),
                ])
            } else {
                Row::from(vec!["Author", &author])
            };
            table.add_row(row);
        }
    }

    println!("{}", table);
}

#[tokio::main]
async fn main() {
    let (config, alex_dir): (Configuration, PathBuf) = read_config_or_exit();

    if let Some(arg) = args().nth(1) {
        match arg.as_str() {
            "refresh" => refresh(config, alex_dir).await,
            "help" => println!("help menu coming soon"),
            _ => println!("type `alex help` for help"),
        }
    } else {
        let index = alex_dir.join(PUBLICATIONS_JSON);
        let all_results: Response =
            serde_json::from_str(&read_to_string(&index).unwrap_or_else(|_| {
                println!("{} could not read index", "[error]".bright_red().bold());
                exit(3);
            }))
            .unwrap_or_else(|_| {
                println!("{} could not parse index", "[error]".bright_red().bold());
                exit(4);
            });
        let options = match all_results {
            Response::WorkResults(v) => v,
            _ => unreachable!(),
        };

        let mut rng = rand::rng();
        let work = options.choose(&mut rng);
        if let Some(work) = work {
            pretty_print(work.clone());
        } else {
            println!("no papers available");
        }
    }
}
