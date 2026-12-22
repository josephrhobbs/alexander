// Copyright (c) 2026- Joseph Hobbs
// License: MIT
//! Library for OpenAlex identifiers.

mod author;
mod error;
mod institution;
mod work;

pub use author::AuthorIdentifier;
pub use error::IdentifierError;
pub use institution::InstitutionIdentifier;
pub use work::WorkIdentifier;
