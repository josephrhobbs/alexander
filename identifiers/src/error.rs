// Copyright (c) 2026- Joseph Hobbs
// License: MIT
//! Identifier parsing errors.

use std::error::Error;

#[derive(Clone, Debug)]
/// Identifier parsing error.
pub enum IdentifierError {
    /// Missing prefix.
    MissingPrefix(char),

    /// Unknown error type.
    Unknown(String),
}

impl<T: Error> From<T> for IdentifierError {
    fn from(err: T) -> Self {
        Self::Unknown(err.to_string())
    }
}
