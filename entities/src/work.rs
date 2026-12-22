// Copyright (c) 2026- Joseph Hobbs
// License: MIT
//! OpenAlex work (publication).

use serde::{Deserialize, Serialize};

use identifiers::WorkIdentifier;

use crate::Authorship;

#[derive(PartialEq, Eq, Clone, Serialize, Deserialize, Debug)]
/// Work (publication) in the OpenAlex database.
pub struct Work {
    /// Unique identifier.
    pub id: WorkIdentifier,

    /// Publication title.
    pub title: Option<String>,

    /// Publication year.
    pub publication_year: Option<u16>,

    /// Authors.
    pub authorships: Option<Vec<Authorship>>,
}

#[test]
fn test_deserialize_work() {
    let work_json = r#"{"id": "W1234", "title": "Electromagnetism"}"#;
    let work: Work = serde_json::from_str(work_json).unwrap();
    assert_eq!(&work.id, "W1234");
    assert_eq!(&work.title.unwrap(), "Electromagnetism");
}
