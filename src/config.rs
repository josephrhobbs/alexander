// Copyright (c) 2026- Joseph Hobbs
// License: MIT
//! Alexander configuration file.

use identifiers::AuthorIdentifier;

use serde::Deserialize;

use openalex::ApiKey;

#[derive(PartialEq, Eq, Deserialize, Debug)]
/// Configuration file for Alexander.
pub struct Configuration {
    #[serde(rename = "api-key")]
    /// API key.
    pub api_key: ApiKey,

    /// List of authors.
    pub authors: Vec<AuthorIdentifier>,
}

#[cfg(test)]
const DEFAULT_CONFIG: &str = include_str!("../alex.toml");

#[test]
fn test_deserialize_default_config() {
    let default_config: Configuration = toml::from_str(DEFAULT_CONFIG).unwrap();
    assert_eq!(
        default_config,
        Configuration {
            api_key: ApiKey::from("<your api key here>".to_string()),
            authors: Vec::new(),
        },
    );
}
