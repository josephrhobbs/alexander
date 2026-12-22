// Copyright (c) 2026- Joseph Hobbs
// License: MIT
//! Library for OpenAlex entities.

mod author;
mod author_position;
mod authorship;
mod cursor;
mod institution;
mod metadata;
mod work;

pub use author::Author;
pub use author_position::AuthorPosition;
pub use authorship::Authorship;
pub use cursor::Cursor;
pub use institution::Institution;
pub use metadata::Metadata;
pub use work::Work;
