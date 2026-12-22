// Copyright (c) 2026- Joseph Hobbs
// License: MIT
//! Request filters.

use identifiers::AuthorIdentifier;

#[derive(Clone, Debug)]
/// OpenAlex API request filters.
pub enum RequestFilter {
    /// Filter by author.
    ByAuthor(AuthorIdentifier),
}

impl From<RequestFilter> for String {
    fn from(filter: RequestFilter) -> String {
        use RequestFilter::*;
        match filter {
            ByAuthor(ident) => format!(
                "&filter=author.id:{}",
                <AuthorIdentifier as Into<String>>::into(ident)
            ),
        }
    }
}
