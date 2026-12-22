// Copyright (c) 2026- Joseph Hobbs
// License: MIT
//! OpenAlex results metadata.

use serde::{Deserialize, Serialize};

use crate::Cursor;

#[derive(PartialEq, Eq, Clone, Deserialize, Serialize, Debug)]
/// Results metadata from an OpenAlex API query.
pub struct Metadata {
    /// Next cursor value.
    pub next_cursor: Option<Cursor>,
}
