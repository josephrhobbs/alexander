// Copyright (c) 2026- Joseph Hobbs
// License: MIT
//! OpenAlex API key.

use serde::{Deserialize, Deserializer};

#[derive(PartialEq, Eq, Clone, Debug)]
/// OpenAlex API key.
pub struct ApiKey(String);

impl From<String> for ApiKey {
    fn from(string: String) -> Self {
        Self(string)
    }
}

impl From<ApiKey> for String {
    fn from(api_key: ApiKey) -> String {
        api_key.0
    }
}

impl<'d> Deserialize<'d> for ApiKey {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'d>,
    {
        let s = String::deserialize(deserializer)?;

        Ok(s.into())
    }
}
