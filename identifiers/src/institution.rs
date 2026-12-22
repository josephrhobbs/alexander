// Copyright (c) 2026- Joseph Hobbs
// License: MIT
//! Institution identifier.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{API_ROOT, IdentifierError};

/// Institution prefix.
const PREFIX: char = 'I';

#[derive(PartialEq, Eq, Clone, Copy, Debug, Hash)]
/// Institution identifier.
pub struct InstitutionIdentifier(pub u64);

impl From<u64> for InstitutionIdentifier {
    fn from(id: u64) -> Self {
        Self(id)
    }
}

impl TryFrom<&str> for InstitutionIdentifier {
    type Error = IdentifierError;

    fn try_from(string: &str) -> Result<Self, Self::Error> {
        if !string.starts_with(PREFIX) {
            return Err(IdentifierError::MissingPrefix(PREFIX));
        }

        let id = str::parse::<u64>(&string[1..])?;
        Ok(Self(id))
    }
}

impl From<InstitutionIdentifier> for String {
    fn from(id: InstitutionIdentifier) -> Self {
        format!("{}{}", PREFIX, id.0)
    }
}

impl Serialize for InstitutionIdentifier {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&format!(
            "{}/{}",
            API_ROOT,
            <InstitutionIdentifier as Into<String>>::into(*self)
        ))
    }
}

impl<'d> Deserialize<'d> for InstitutionIdentifier {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'d>,
    {
        let s = String::deserialize(deserializer)?;

        let id = s
            .rsplit('/')
            .next()
            .ok_or(serde::de::Error::custom("no identifier"))?;
        Ok(<InstitutionIdentifier as TryFrom<&str>>::try_from(id)
            .map_err(|_| serde::de::Error::custom("cannot parse as identifier"))?)
    }
}

#[test]
fn test_parse_institution_identifier() {
    let institution_id = "W12345678";
    let id: Result<InstitutionIdentifier, _> = institution_id.try_into();
    assert!(id.is_ok());
    assert_eq!(id.unwrap(), InstitutionIdentifier(12345678));
}

#[test]
fn test_institution_identifier_to_string() {
    let id: InstitutionIdentifier = 12345678.into();
    let institution_id: String = id.into();
    assert_eq!(&institution_id, "W12345678");
}
