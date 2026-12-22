// Copyright (c) 2026- Joseph Hobbs
// License: MIT
//! Request builder.

use std::{thread, time::Duration};

use entities::{Cursor, Work};

use identifiers::{AuthorIdentifier, InstitutionIdentifier, WorkIdentifier};

use crate::{ApiKey, PaginatedResponse, RequestFilter, RequestType, Response};

/// API endpoint.
const API: &str = "https://api.openalex.org";

/// Default number of results per page.
const DEFAULT_PER_PAGE: usize = 100;

#[derive(Clone, Debug)]
/// OpenAlex API request builder.
pub struct RequestBuilder {
    /// API key.
    api_key: Option<ApiKey>,

    /// Request type.
    request_type: RequestType,

    /// Request filters.
    filters: Vec<RequestFilter>,

    /// Number of results per page, for paginated responses.
    per_page: usize,

    /// Pagination cursor.
    cursor: Option<Cursor>,
}

impl RequestBuilder {
    /// Construct a new request to search publications.
    pub fn search() -> Self {
        Self {
            api_key: None,
            request_type: RequestType::SearchPublications,
            filters: Vec::new(),
            per_page: DEFAULT_PER_PAGE,
            cursor: Some(Cursor::new()),
        }
    }

    /// Construct a new request to search an author.
    pub fn author(author: AuthorIdentifier) -> Self {
        Self {
            api_key: None,
            request_type: RequestType::Author(author),
            filters: Vec::new(),
            per_page: DEFAULT_PER_PAGE,
            cursor: None,
        }
    }

    /// Construct a new request to search a work (publication).
    pub fn work(work: WorkIdentifier) -> Self {
        Self {
            api_key: None,
            request_type: RequestType::Publication(work),
            filters: Vec::new(),
            per_page: DEFAULT_PER_PAGE,
            cursor: None,
        }
    }

    /// Construct a new request to search an institution.
    pub fn institution(institution: InstitutionIdentifier) -> Self {
        Self {
            api_key: None,
            request_type: RequestType::Institution(institution),
            filters: Vec::new(),
            per_page: DEFAULT_PER_PAGE,
            cursor: None,
        }
    }

    /// Add an API key.
    pub fn with_api_key(mut self, api_key: ApiKey) -> Self {
        self.api_key = Some(api_key);
        self
    }

    /// Filter by author.
    pub fn filter_by_author(mut self, author: AuthorIdentifier) -> Self {
        self.filters.push(RequestFilter::ByAuthor(author));
        self
    }

    /// Build an API endpoint from this request.
    fn url(&self) -> Option<String> {
        let base = match self.request_type {
            RequestType::SearchPublications => String::from("works"),
            RequestType::Publication(p) => {
                format!("works/{}", <WorkIdentifier as Into<String>>::into(p))
            }
            RequestType::Author(a) => {
                format!("authors/{}", <AuthorIdentifier as Into<String>>::into(a))
            }
            RequestType::Institution(i) => format!(
                "institutions/{}",
                <InstitutionIdentifier as Into<String>>::into(i)
            ),
        };
        let mut url = format!("{}/{}", API, base);

        // If no API key, exit
        let key = self.api_key.clone()?;
        url.push_str(&format!("?api_key={}", <ApiKey as Into<String>>::into(key)));

        // Add filters
        for filter in &self.filters {
            url.push_str(&<RequestFilter as Into<String>>::into(filter.clone()));
        }

        // Add page size and cursor, if cursor exists
        if let Some(ref c) = self.cursor {
            url.push_str(&format!("&per_page={}", self.per_page));
            url.push_str(&format!(
                "&cursor={}",
                <Cursor as Into<String>>::into(c.clone())
            ));
        }

        Some(url)
    }

    /// Make one or more API requests, returning the information found.
    pub async fn request(mut self) -> Option<Response> {
        // Pool connections
        let client = reqwest::Client::new();

        let mut depaginated_results: Vec<Work> = Vec::new();
        loop {
            let url = self.url()?;

            let response = client.get(url).send().await.ok()?;
            let response_str: String = response.text().await.ok()?;
            let response: PaginatedResponse = serde_json::from_str(&response_str).unwrap();
            // println!("response: {:#?}", response);

            // Paginated responses need new requests
            match response {
                PaginatedResponse::WorkResults { meta, results } => {
                    depaginated_results.extend(results);
                    if let Some(c) = meta.next_cursor {
                        self.cursor = Some(c);

                        // Avoid hitting rate limit
                        thread::sleep(Duration::from_millis(100));
                    } else {
                        return Some(Response::WorkResults(depaginated_results));
                    }
                }
                PaginatedResponse::Work(work) => return Some(Response::Work(work)),
                PaginatedResponse::Author(author) => return Some(Response::Author(author)),
                PaginatedResponse::Institution(institution) => {
                    return Some(Response::Institution(institution));
                }
            }
        }
    }
}
