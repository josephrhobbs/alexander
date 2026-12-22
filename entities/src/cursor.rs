// Copyright (c) 2026- Joseph Hobbs
// License: MIT
//! OpenAlex API cursor, supporting pagination.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(PartialEq, Eq, Clone, Debug)]
/// OpenAlex API cursor.
pub enum Cursor {
    /// First page.
    FirstPage,

    /// Subsequent page.
    PageBy(String),
}

impl Cursor {
    pub fn new() -> Self {
        Self::FirstPage
    }
}

impl From<Cursor> for String {
    fn from(cursor: Cursor) -> Self {
        match cursor {
            Cursor::FirstPage => "*".to_string(),
            Cursor::PageBy(s) => s,
        }
    }
}

impl<'d> Deserialize<'d> for Cursor {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'d>,
    {
        let s = String::deserialize(deserializer)?;

        if s == "*" {
            Ok(Cursor::FirstPage)
        } else {
            Ok(Cursor::PageBy(s))
        }
    }
}

impl Serialize for Cursor {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Cursor::FirstPage => serializer.serialize_str("*"),
            Cursor::PageBy(s) => serializer.serialize_str(s),
        }
    }
}

#[test]
fn test_deserialize_cursor() {
    let cursor_str = r#""1234""#;
    let cursor: Cursor = serde_json::from_str(cursor_str).unwrap();
    assert_eq!(cursor, Cursor::PageBy("1234".to_string()));
}

#[test]
fn test_deserialize_empty_cursor() {
    let cursor_str = r#""*""#;
    let cursor: Cursor = serde_json::from_str(cursor_str).unwrap();
    assert_eq!(cursor, Cursor::FirstPage);
}
