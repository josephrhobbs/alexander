// Copyright (c) 2026- Joseph Hobbs
// License: MIT
//! OpenAlex author position.

use serde::{Deserialize, Serialize};

#[derive(PartialEq, Eq, Clone, Deserialize, Serialize, Debug)]
/// Author position in the OpenAlex database.
pub enum AuthorPosition {
    #[serde(rename = "first")]
    /// First author.
    First,

    #[serde(rename = "last")]
    /// Last author.
    Last,

    #[serde(rename = "middle")]
    /// Neither the first nor the last author.
    Middle,
}
