// Copyright (c) 2026- Joseph Hobbs
// License: MIT
//! OpenAlex API response.

use entities::{Author, Institution, Metadata, Work};

use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Debug)]
#[serde(untagged)]
/// OpenAlex API paginated response.
pub enum PaginatedResponse {
    /// List of work results, potentially paginated.
    WorkResults { meta: Metadata, results: Vec<Work> },

    /// Information about a work (publication).
    Work(Work),

    /// Information about an author.
    Author(Author),

    /// Information about an institution.
    Institution(Institution),
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(untagged)]
/// Depaginated OpenAlex API response.
pub enum Response {
    /// List of work results, potentially paginated.
    WorkResults(Vec<Work>),

    /// Information about a work (publication).
    Work(Work),

    /// Information about an author.
    Author(Author),

    /// Information about an institution.
    Institution(Institution),
}
