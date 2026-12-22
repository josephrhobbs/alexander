// Copyright (c) 2026- Joseph Hobbs
// License: MIT
//! OpenAlex author.

use serde::{Deserialize, Serialize};

use identifiers::AuthorIdentifier;

#[derive(PartialEq, Eq, Clone, Serialize, Deserialize, Debug)]
/// Author in the OpenAlex database.
pub struct Author {
    /// Unique identifier.
    pub id: Option<AuthorIdentifier>,

    /// Display name.
    pub display_name: String,
}

#[test]
fn test_deserialize_author() {
    let author_json = r#"{"id": "A1234", "display_name": "John Doe"}"#;
    let author: Author = serde_json::from_str(author_json).unwrap();
    assert_eq!(&author.id, "A1234");
    assert_eq!(&author.display_name, "John Doe");
}
