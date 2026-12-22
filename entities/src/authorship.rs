// Copyright (c) 2026- Joseph Hobbs
// License: MIT
//! OpenAlex authorship.

use serde::{Deserialize, Serialize};

use crate::{Author, AuthorPosition, Institution};

#[derive(PartialEq, Eq, Clone, Serialize, Deserialize, Debug)]
/// Authorship in the OpenAlex database.
///
/// An `Authorship` is similar to, but very distinct from, an `Author`.  An `Author`
/// is a specific researcher, and their information (e.g. their ORCID or their OpenAlex
/// identifier) remains with them throughout their research careers.  An `Authorship`
/// exists only at one point in time, and is created when a researcher attaches their
/// name to a publication.  An `Authorship` includes information about "where on the byline"
/// that researcher's name is (such as first author or senior author), whether this
/// researcher is the corresponding author for this publication, and which institution(s)
/// this researcher was actively affiliated with at the time of publication.
pub struct Authorship {
    /// Author position.
    pub author_position: AuthorPosition,

    /// Author.
    pub author: Author,

    /// Is this author the corresponding author?
    pub is_corresponding: bool,

    /// Affiliated institutions.
    pub institutions: Option<Vec<Institution>>,
}
