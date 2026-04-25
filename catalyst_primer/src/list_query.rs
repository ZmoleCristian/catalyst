//! Wire-level parser for the fixed list-endpoint query schema.
//!
//! All Catablast list endpoints share one query shape:
//!
//! ```text
//! GET /api/{resource}?page=1&page_size=50&sort=-created_at&filter[role]=admin
//! ```
//!
//! - `page` — 1-indexed; defaults to `1`.
//! - `page_size` — defaults to [`DEFAULT_PAGE_SIZE`]; clamped to
//!   [`MAX_PAGE_SIZE`].
//! - `sort` — single column; optional `-` prefix flips to descending.
//! - `filter[col]=val` — repeatable; column whitelisting is enforced at the
//!   flow layer using the primer's `.filtered_by([...])` list, NOT here.
//!
//! The parser is wire-level only: it produces a typed [`ListQuery`] from a raw
//! query string and rejects malformed numeric / sort syntax. Whether a column
//! is allowed to be filtered or sorted is a **flow-layer** decision driven by
//! the per-resource primer.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Default page size when the client omits `page_size`.
pub const DEFAULT_PAGE_SIZE: u32 = 50;

/// Hard cap on `page_size`. Requests above this are clamped down.
pub const MAX_PAGE_SIZE: u32 = 200;

/// Default page number when `page` is omitted (1-indexed).
pub const DEFAULT_PAGE: u32 = 1;

/// Errors produced by [`ListQuery::parse`].
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ListQueryError {
    /// `page` was not a positive integer.
    #[error("invalid `page` value `{0}` — expected positive integer")]
    InvalidPage(String),
    /// `page_size` was not a positive integer.
    #[error("invalid `page_size` value `{0}` — expected positive integer")]
    InvalidPageSize(String),
    /// `sort` was empty or referenced no column after the `-` prefix.
    #[error("invalid `sort` value `{0}` — expected `col` or `-col`")]
    InvalidSort(String),
    /// A `filter[...]` parameter was malformed (missing `]`, empty col, etc.).
    #[error("invalid filter key `{0}` — expected `filter[col]`")]
    InvalidFilterKey(String),
}

/// Parsed list-endpoint query parameters.
///
/// Constructed from a raw query string via [`ListQuery::parse`]. The fields
/// are wire-level: column whitelisting against the primer's
/// `.filtered_by([...])` / `.sortable_by([...])` happens at the flow layer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListQuery {
    /// 1-indexed page number.
    pub page: u32,
    /// Page size, clamped to [`MAX_PAGE_SIZE`].
    pub page_size: u32,
    /// Single sort column. `None` if `sort` was not supplied — the flow layer
    /// then falls back to the primer's `.default_sort(...)`.
    pub sort: Option<SortSpec>,
    /// `filter[col]=val` map. Repeated keys keep the **last** value
    /// (deterministic, matches typical web framework behaviour).
    pub filters: HashMap<String, String>,
}

/// One sort directive: a column name and a direction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SortSpec {
    /// Column name (validation against `.sortable_by([...])` is the flow's
    /// job).
    pub column: String,
    /// Sort direction.
    pub direction: SortDir,
}

/// Sort direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SortDir {
    /// Ascending (default — `sort=col`).
    Asc,
    /// Descending — `sort=-col`.
    Desc,
}

impl ListQuery {
    /// Parse the query string portion of a list-endpoint URL.
    ///
    /// Accepts the part after the `?` (no leading `?`). An empty input yields
    /// the default-paged unsorted view: `page=1&page_size=50`.
    ///
    /// `page_size` above [`MAX_PAGE_SIZE`] is silently clamped — clients
    /// asking for more get the cap, not an error. Other numeric / structural
    /// errors return [`ListQueryError`].
    pub fn parse(query_string: &str) -> Result<Self, ListQueryError> {
        let mut page: u32 = DEFAULT_PAGE;
        let mut page_size: u32 = DEFAULT_PAGE_SIZE;
        let mut sort: Option<SortSpec> = None;
        let mut filters: HashMap<String, String> = HashMap::new();

        if query_string.is_empty() {
            return Ok(Self {
                page,
                page_size,
                sort,
                filters,
            });
        }

        for pair in query_string.split('&') {
            if pair.is_empty() {
                continue;
            }
            let (raw_key, raw_val) = match pair.split_once('=') {
                Some((k, v)) => (k, v),
                None => (pair, ""),
            };
            let key = percent_decode(raw_key);
            let val = percent_decode(raw_val);

            match key.as_str() {
                "page" => {
                    let n: u32 = val
                        .parse()
                        .map_err(|_| ListQueryError::InvalidPage(val.clone()))?;
                    if n == 0 {
                        return Err(ListQueryError::InvalidPage(val));
                    }
                    page = n;
                }
                "page_size" => {
                    let n: u32 = val
                        .parse()
                        .map_err(|_| ListQueryError::InvalidPageSize(val.clone()))?;
                    if n == 0 {
                        return Err(ListQueryError::InvalidPageSize(val));
                    }
                    page_size = n.min(MAX_PAGE_SIZE);
                }
                "sort" => {
                    sort = Some(parse_sort(&val)?);
                }
                k if k.starts_with("filter[") => {
                    let col = k
                        .strip_prefix("filter[")
                        .and_then(|rest| rest.strip_suffix(']'))
                        .ok_or_else(|| ListQueryError::InvalidFilterKey(k.to_string()))?;
                    if col.is_empty() {
                        return Err(ListQueryError::InvalidFilterKey(k.to_string()));
                    }
                    filters.insert(col.to_string(), val);
                }
                _ => {
                    // Unknown keys are ignored at the wire layer — the flow
                    // layer is responsible for rejecting unexpected params if
                    // it cares.
                }
            }
        }

        Ok(Self {
            page,
            page_size,
            sort,
            filters,
        })
    }
}

fn parse_sort(raw: &str) -> Result<SortSpec, ListQueryError> {
    if raw.is_empty() {
        return Err(ListQueryError::InvalidSort(raw.to_string()));
    }
    let (direction, column) = if let Some(rest) = raw.strip_prefix('-') {
        (SortDir::Desc, rest)
    } else {
        (SortDir::Asc, raw)
    };
    if column.is_empty() {
        return Err(ListQueryError::InvalidSort(raw.to_string()));
    }
    Ok(SortSpec {
        column: column.to_string(),
        direction,
    })
}

/// Minimal `application/x-www-form-urlencoded` decode: `+` → space, `%XX` →
/// byte. Pure-Rust, no extra deps; sufficient for the small key/value space
/// the list contract uses (numbers, ascii column names, short filter values).
fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hi = (bytes[i + 1] as char).to_digit(16);
                let lo = (bytes[i + 2] as char).to_digit(16);
                if let (Some(h), Some(l)) = (hi, lo) {
                    out.push((h * 16 + l) as u8);
                    i += 3;
                } else {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8(out).unwrap_or_else(|e| String::from_utf8_lossy(&e.into_bytes()).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_string_yields_defaults() {
        let q = ListQuery::parse("").unwrap();
        assert_eq!(q.page, 1);
        assert_eq!(q.page_size, 50);
        assert!(q.sort.is_none());
        assert!(q.filters.is_empty());
    }

    #[test]
    fn paging_overrides_apply() {
        let q = ListQuery::parse("page=3&page_size=25").unwrap();
        assert_eq!(q.page, 3);
        assert_eq!(q.page_size, 25);
    }

    #[test]
    fn page_size_is_capped() {
        let q = ListQuery::parse("page_size=999").unwrap();
        assert_eq!(q.page_size, MAX_PAGE_SIZE);
    }

    #[test]
    fn page_zero_is_rejected() {
        assert!(matches!(
            ListQuery::parse("page=0").unwrap_err(),
            ListQueryError::InvalidPage(_)
        ));
    }

    #[test]
    fn page_size_zero_is_rejected() {
        assert!(matches!(
            ListQuery::parse("page_size=0").unwrap_err(),
            ListQueryError::InvalidPageSize(_)
        ));
    }

    #[test]
    fn sort_asc_and_desc() {
        let q = ListQuery::parse("sort=name").unwrap();
        let s = q.sort.unwrap();
        assert_eq!(s.column, "name");
        assert_eq!(s.direction, SortDir::Asc);

        let q = ListQuery::parse("sort=-created_at").unwrap();
        let s = q.sort.unwrap();
        assert_eq!(s.column, "created_at");
        assert_eq!(s.direction, SortDir::Desc);
    }

    #[test]
    fn empty_sort_rejected() {
        assert!(matches!(
            ListQuery::parse("sort=").unwrap_err(),
            ListQueryError::InvalidSort(_)
        ));
        assert!(matches!(
            ListQuery::parse("sort=-").unwrap_err(),
            ListQueryError::InvalidSort(_)
        ));
    }

    #[test]
    fn filters_collected() {
        let q = ListQuery::parse("filter[role]=admin&filter[status]=active").unwrap();
        assert_eq!(q.filters.get("role").map(String::as_str), Some("admin"));
        assert_eq!(q.filters.get("status").map(String::as_str), Some("active"));
    }

    #[test]
    fn malformed_filter_key_rejected() {
        assert!(matches!(
            ListQuery::parse("filter[role=x").unwrap_err(),
            ListQueryError::InvalidFilterKey(_)
        ));
        assert!(matches!(
            ListQuery::parse("filter[]=x").unwrap_err(),
            ListQueryError::InvalidFilterKey(_)
        ));
    }

    #[test]
    fn unknown_keys_ignored() {
        let q = ListQuery::parse("page=2&junk=1&also=stuff").unwrap();
        assert_eq!(q.page, 2);
    }

    #[test]
    fn percent_decoding_in_filter_value() {
        let q = ListQuery::parse("filter[name]=hello%20world").unwrap();
        assert_eq!(q.filters.get("name").map(String::as_str), Some("hello world"));
    }
}
