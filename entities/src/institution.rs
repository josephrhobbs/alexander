// Copyright (c) 2026- Joseph Hobbs
// License: MIT
//! OpenAlex institution.

use serde::{Deserialize, Serialize};

use identifiers::InstitutionIdentifier;

#[derive(PartialEq, Eq, Clone, Serialize, Deserialize, Debug)]
/// Institution in the OpenAlex database.
pub struct Institution {
    /// Unique identifier.
    pub id: InstitutionIdentifier,

    /// Display name.
    pub display_name: Option<String>,
}

#[test]
fn test_deserialize_institution() {
    let institution_json = r#"{"id": "I1234", "display_name": "Hustler University"}"#;
    let institution: Institution = serde_json::from_str(institution_json).unwrap();
    assert_eq!(&institution.id, "I1234");
    assert_eq!(&institution.display_name.unwrap(), "Hustler University");
}
