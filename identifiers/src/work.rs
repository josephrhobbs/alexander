// Copyright (c) 2026- Joseph Hobbs
// License: MIT
//! Work identifier.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{API_ROOT, IdentifierError};

/// Work prefix.
const PREFIX: char = 'W';

#[derive(PartialEq, Eq, Clone, Copy, Debug, Hash)]
/// Work identifier.
pub struct WorkIdentifier(pub u64);

impl From<u64> for WorkIdentifier {
    fn from(id: u64) -> Self {
        Self(id)
    }
}

impl TryFrom<&str> for WorkIdentifier {
    type Error = IdentifierError;

    fn try_from(string: &str) -> Result<Self, Self::Error> {
        if !string.starts_with(PREFIX) {
            return Err(IdentifierError::MissingPrefix(PREFIX));
        }

        let id = str::parse::<u64>(&string[1..])?;
        Ok(Self(id))
    }
}

impl From<WorkIdentifier> for String {
    fn from(id: WorkIdentifier) -> Self {
        format!("{}{}", PREFIX, id.0)
    }
}

impl Serialize for WorkIdentifier {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&format!(
            "{}/{}",
            API_ROOT,
            <WorkIdentifier as Into<String>>::into(*self)
        ))
    }
}

impl<'d> Deserialize<'d> for WorkIdentifier {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'d>,
    {
        let s = String::deserialize(deserializer)?;

        let id = s
            .rsplit('/')
            .next()
            .ok_or(serde::de::Error::custom("no identifier"))?;
        Ok(<WorkIdentifier as TryFrom<&str>>::try_from(id)
            .map_err(|_| serde::de::Error::custom("cannot parse as identifier"))?)
    }
}

#[test]
fn test_parse_work_identifier() {
    let work_id = "W12345678";
    let id: Result<WorkIdentifier, _> = work_id.try_into();
    assert!(id.is_ok());
    assert_eq!(id.unwrap(), WorkIdentifier(12345678));
}

#[test]
fn test_work_identifier_to_string() {
    let id: WorkIdentifier = 12345678.into();
    let work_id: String = id.into();
    assert_eq!(&work_id, "W12345678");
}
