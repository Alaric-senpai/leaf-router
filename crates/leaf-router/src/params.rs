//! Untyped route parameters, as matched from a path.

/// A single route parameter value: one segment, or many for catch-alls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParamValue {
    /// A single segment value.
    One(String),
    /// Multiple segment values from a catch-all.
    Many(Vec<String>),
}

impl ParamValue {
    /// Returns the first value, if any.
    pub fn first(&self) -> Option<&str> {
        match self {
            Self::One(value) => Some(value),
            Self::Many(values) => values.first().map(String::as_str),
        }
    }

    /// Returns all values.
    pub fn all(&self) -> Vec<&str> {
        match self {
            Self::One(value) => vec![value.as_str()],
            Self::Many(values) => values.iter().map(String::as_str).collect(),
        }
    }
}

/// Order-preserving map from parameter name to value.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParamMap {
    entries: Vec<(String, ParamValue)>,
}

impl ParamMap {
    /// Builds a map from name/value pairs in match order.
    pub fn from_pairs<I, S>(pairs: I) -> Self
    where
        I: IntoIterator<Item = (S, ParamValue)>,
        S: Into<String>,
    {
        Self {
            entries: pairs
                .into_iter()
                .map(|(name, value)| (name.into(), value))
                .collect(),
        }
    }

    /// Looks up a parameter by name.
    pub fn get(&self, name: &str) -> Option<&ParamValue> {
        self.entries
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value)
    }

    /// Looks up a parameter and returns its first value as a string slice.
    pub fn get_str(&self, name: &str) -> Option<&str> {
        self.get(name).and_then(ParamValue::first)
    }

    /// Looks up a parameter and returns all of its values.
    pub fn get_all(&self, name: &str) -> Vec<&str> {
        self.get(name).map_or_else(Vec::new, ParamValue::all)
    }

    /// Iterates over `(name, value)` pairs in match order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &ParamValue)> {
        self.entries.iter().map(|(k, v)| (k.as_str(), v))
    }

    /// Number of parameters.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the map is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
