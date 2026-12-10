//! Owned URL path, search string, and fragment for the current location.

use std::cell::OnceCell;

use crate::error::RouteError;
use crate::search_params::SearchParams;

/// Maximum accepted path length in bytes (after percent-decoding).
pub const MAX_PATH_BYTES: usize = 2048;
/// Maximum accepted segment count in a path.
pub const MAX_SEGMENTS: usize = 128;
/// Maximum accepted raw search-string length in bytes.
pub const MAX_SEARCH_BYTES: usize = 8192;

/// A normalized, owned URL location.
#[derive(Debug, Clone)]
pub struct Location {
    path: String,
    search: String,
    hash: Option<String>,
    parsed: OnceCell<SearchParams>,
}

impl Location {
    /// Parses `input` into a normalized location.
    ///
    /// The path is percent-decoded strictly: malformed escapes, non-UTF-8
    /// decodings, embedded slashes/backslashes, control characters, and
    /// `.`/`..` segments are rejected.
    ///
    /// # Errors
    /// Returns [`RouteError`] when the input violates the rules above or
    /// exceeds the length/segment caps.
    pub fn parse(input: &str) -> Result<Self, RouteError> {
        if input.len() > MAX_PATH_BYTES + MAX_SEARCH_BYTES + 64 {
            return Err(RouteError::PathTooLong);
        }
        let (before_hash, hash) = match input.split_once('#') {
            Some((head, tail)) => (head, Some(tail.to_string())),
            None => (input, None),
        };
        let (raw_path, search) = match before_hash.split_once('?') {
            Some((head, tail)) => {
                if tail.len() > MAX_SEARCH_BYTES {
                    return Err(RouteError::SearchTooLong);
                }
                (head, tail.to_string())
            }
            None => (before_hash, String::new()),
        };
        let path = normalize_path(raw_path)?;
        Ok(Self {
            path,
            search,
            hash,
            parsed: OnceCell::new(),
        })
    }

    /// Creates a location from an already-normalized path plus raw search
    /// and hash parts. Used by generated code that builds paths itself.
    pub fn from_parts(
        path: String,
        search: String,
        hash: Option<String>,
    ) -> Result<Self, RouteError> {
        if path.len() > MAX_PATH_BYTES {
            return Err(RouteError::PathTooLong);
        }
        if search.len() > MAX_SEARCH_BYTES {
            return Err(RouteError::SearchTooLong);
        }
        Ok(Self {
            path,
            search,
            hash,
            parsed: OnceCell::new(),
        })
    }

    /// The decoded, normalized path. Always starts with `/`.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// The raw (still encoded) search string without the leading `?`.
    pub fn search(&self) -> &str {
        &self.search
    }

    /// The fragment without the leading `#`, if present.
    pub fn hash(&self) -> Option<&str> {
        self.hash.as_deref()
    }

    /// Lazily parsed search parameters.
    pub fn search_params(&self) -> &SearchParams {
        self.parsed
            .get_or_init(|| SearchParams::parse(&self.search))
    }

    /// The path split into decoded segments (root path yields none).
    pub fn segments(&self) -> Vec<&str> {
        self.path
            .split('/')
            .filter(|segment| !segment.is_empty())
            .collect()
    }

    /// Serializes back to a URL string with path segments re-encoded.
    pub fn to_url_string(&self) -> String {
        let mut out = String::new();
        for segment in self.path.split('/').filter(|s| !s.is_empty()) {
            out.push('/');
            out.push_str(&encode_segment(segment));
        }
        if out.is_empty() {
            out.push('/');
        }
        if !self.search.is_empty() {
            out.push('?');
            out.push_str(&self.search);
        }
        if let Some(hash) = &self.hash {
            out.push('#');
            out.push_str(hash);
        }
        out
    }
}

impl Default for Location {
    fn default() -> Self {
        Self {
            path: "/".to_string(),
            search: String::new(),
            hash: None,
            parsed: OnceCell::new(),
        }
    }
}

impl PartialEq for Location {
    fn eq(&self, other: &Self) -> bool {
        self.path == other.path && self.search == other.search && self.hash == other.hash
    }
}

impl Eq for Location {}

fn normalize_path(raw: &str) -> Result<String, RouteError> {
    if raw.is_empty() {
        return Ok("/".to_string());
    }
    let mut segments: Vec<String> = Vec::new();
    for raw_segment in raw.split('/') {
        if raw_segment.is_empty() {
            continue;
        }
        let decoded = decode_segment_strict(raw_segment)?;
        if decoded == "." || decoded == ".." {
            return Err(RouteError::InvalidSegment(raw_segment.to_string()));
        }
        if decoded.is_empty() {
            continue;
        }
        segments.push(decoded);
    }
    if segments.len() > MAX_SEGMENTS {
        return Err(RouteError::TooManySegments);
    }
    let normalized = if segments.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", segments.join("/"))
    };
    if normalized.len() > MAX_PATH_BYTES {
        return Err(RouteError::PathTooLong);
    }
    Ok(normalized)
}

fn hex_val(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn decode_segment_strict(raw: &str) -> Result<String, RouteError> {
    let bytes = raw.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return Err(RouteError::InvalidEncoding(raw.to_string()));
            }
            let hi = hex_val(bytes[i + 1])
                .ok_or_else(|| RouteError::InvalidEncoding(raw.to_string()))?;
            let lo = hex_val(bytes[i + 2])
                .ok_or_else(|| RouteError::InvalidEncoding(raw.to_string()))?;
            out.push((hi << 4) | lo);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    let decoded =
        String::from_utf8(out).map_err(|_| RouteError::InvalidEncoding(raw.to_string()))?;
    if decoded.contains('/') || decoded.contains('\\') || decoded.chars().any(|c| c.is_control()) {
        return Err(RouteError::InvalidSegment(raw.to_string()));
    }
    Ok(decoded)
}

fn encode_segment(segment: &str) -> String {
    let mut out = String::with_capacity(segment.len());
    for &byte in segment.as_bytes() {
        let keep = byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'.'
                    | b'_'
                    | b'~'
                    | b'!'
                    | b'$'
                    | b'&'
                    | b'\''
                    | b'('
                    | b')'
                    | b'*'
                    | b'+'
                    | b','
                    | b';'
                    | b'='
                    | b'@'
                    | b':'
            );
        if keep {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}
