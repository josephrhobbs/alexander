// Copyright (c) 2026- Joseph Hobbs
// License: MIT
//! Author identifier.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{API_ROOT, IdentifierError};

/// Author prefix.
const PREFIX: char = 'A';

#[derive(PartialEq, Eq, Clone, Copy, Debug, Hash)]
/// Author identifier.
pub struct AuthorIdentifier(pub u64);

impl From<u64> for AuthorIdentifier {
    fn from(id: u64) -> Self {
        Self(id)
    }
}

impl TryFrom<&str> for AuthorIdentifier {
    type Error = IdentifierError;

    fn try_from(string: &str) -> Result<Self, Self::Error> {
        if !string.starts_with(PREFIX) {
            return Err(IdentifierError::MissingPrefix(PREFIX));
        }

        let id = str::parse::<u64>(&string[1..])?;
        Ok(Self(id))
    }
}

impl From<AuthorIdentifier> for String {
    fn from(id: AuthorIdentifier) -> Self {
        format!("{}{}", PREFIX, id.0)
    }
}

impl Serialize for AuthorIdentifier {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&format!(
            "{}/{}",
            API_ROOT,
            <AuthorIdentifier as Into<String>>::into(*self)
        ))
    }
}

impl<'d> Deserialize<'d> for AuthorIdentifier {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'d>,
    {
        let s = String::deserialize(deserializer)?;

        let id = s
            .rsplit('/')
            .next()
            .ok_or(serde::de::Error::custom("no identifier"))?;
        Ok(<AuthorIdentifier as TryFrom<&str>>::try_from(id)
            .map_err(|_| serde::de::Error::custom("cannot parse as identifier"))?)
    }
}

#[test]
fn test_parse_author_identifier() {
    let author_id = "A12345678";
    let id: Result<AuthorIdentifier, _> = author_id.try_into();
    assert!(id.is_ok());
    assert_eq!(id.unwrap(), AuthorIdentifier(12345678));
}

#[test]
fn test_author_identifier_to_string() {
    let id: AuthorIdentifier = 12345678.into();
    let author_id: String = id.into();
    assert_eq!(&author_id, "A12345678");
}
