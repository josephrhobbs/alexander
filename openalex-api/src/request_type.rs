// Copyright (c) 2026- Joseph Hobbs
// License: MIT
//! Request types.

use identifiers::{AuthorIdentifier, InstitutionIdentifier, WorkIdentifier};

#[derive(Clone, Copy, Debug)]
/// OpenAlex API request types.
pub enum RequestType {
    /// Search the literature for specific publications.
    SearchPublications,

    /// Learn more about one specific publication.
    Publication(WorkIdentifier),

    /// Learn more about one specific author.
    Author(AuthorIdentifier),

    /// Learn more about one specific institution.
    Institution(InstitutionIdentifier),
}
