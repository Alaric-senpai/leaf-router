//! A bounded navigation history: entries plus a cursor.

use crate::error::RouteError;
use crate::location::Location;

/// Linear back/forward history with a configurable capacity.
#[derive(Debug, Clone)]
pub struct History {
    entries: Vec<Location>,
    scrolls: Vec<f32>,
    cursor: usize,
    capacity: usize,
}

impl History {
    /// Creates a history seeded with `initial`, holding at most
    /// `capacity` entries (minimum 1).
    pub fn with_capacity(initial: Location, capacity: usize) -> Self {
        Self {
            entries: vec![initial],
            scrolls: vec![0.0],
            cursor: 0,
            capacity: capacity.max(1),
        }
    }

    /// Creates a history seeded with `initial` and the given capacity;
    /// see [`History::with_capacity`].
    pub fn new(initial: Location, capacity: usize) -> Self {
        Self::with_capacity(initial, capacity)
    }

    /// The entry at the cursor.
    pub fn current(&self) -> &Location {
        &self.entries[self.cursor]
    }

    /// The entry at the cursor, owned clone.
    pub fn current_location(&self) -> Location {
        self.entries[self.cursor].clone()
    }

    /// The scroll offset stored for the entry at the cursor, in pixels.
    pub fn scroll_offset(&self) -> f32 {
        self.scrolls.get(self.cursor).copied().unwrap_or(0.0)
    }

    /// Every stored scroll offset, aligned with [`History::entries`].
    pub fn scroll_offsets(&self) -> &[f32] {
        &self.scrolls
    }

    /// Stores `offset` (in pixels) for the entry at the cursor. The
    /// value is restored by the application after rendering that entry;
    /// see the scroll restoration guide.
    pub fn set_current_scroll_offset(&mut self, offset: f32) {
        if let Some(slot) = self.scrolls.get_mut(self.cursor) {
            *slot = offset;
        }
    }

    /// Pushes a new entry, truncating any forward entries.
    pub fn push(&mut self, location: Location) {
        self.entries.truncate(self.cursor + 1);
        self.scrolls.truncate(self.cursor + 1);
        self.entries.push(location);
        self.scrolls.push(0.0);
        self.cursor += 1;
        while self.entries.len() > self.capacity {
            self.entries.remove(0);
            self.scrolls.remove(0);
            self.cursor = self.cursor.saturating_sub(1);
        }
    }

    /// Replaces the entry at the cursor without moving it. The stored
    /// scroll offset for the entry resets to the top.
    pub fn replace(&mut self, location: Location) {
        self.entries[self.cursor] = location;
        if let Some(slot) = self.scrolls.get_mut(self.cursor) {
            *slot = 0.0;
        }
    }

    /// Moves one entry back; returns false at the boundary.
    pub fn back(&mut self) -> bool {
        if self.can_go_back() {
            self.cursor -= 1;
            true
        } else {
            false
        }
    }

    /// Moves one entry forward; returns false at the boundary.
    pub fn forward(&mut self) -> bool {
        if self.can_go_forward() {
            self.cursor += 1;
            true
        } else {
            false
        }
    }

    /// Whether [`History::back`] would move.
    pub fn can_go_back(&self) -> bool {
        self.cursor > 0
    }

    /// Whether [`History::forward`] would move.
    pub fn can_go_forward(&self) -> bool {
        self.cursor + 1 < self.entries.len()
    }

    /// Number of entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether there are no entries (cannot happen after construction,
    /// kept for API symmetry).
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Cursor position within the entry list.
    pub fn index(&self) -> usize {
        self.cursor
    }

    /// All entries, oldest first.
    pub fn entries(&self) -> &[Location] {
        &self.entries
    }

    /// Serializes every entry to its URL string. The app chooses where
    /// to persist these; the router has no serialization dependency.
    pub fn to_paths(&self) -> Vec<String> {
        self.entries.iter().map(Location::to_url_string).collect()
    }

    /// Rebuilds a history from [`History::to_paths`] output. An empty
    /// input yields a single root entry.
    ///
    /// # Errors
    /// Returns [`RouteError`] if any stored path fails to parse.
    pub fn from_paths(paths: Vec<String>, capacity: usize) -> Result<Self, RouteError> {
        let mut locations: Vec<Location> = Vec::with_capacity(paths.len());
        for path in &paths {
            locations.push(Location::parse(path)?);
        }
        if locations.is_empty() {
            locations.push(Location::default());
        }
        let capacity = capacity.max(1);
        if locations.len() > capacity {
            let drop = locations.len() - capacity;
            locations.drain(..drop);
        }
        let cursor = locations.len() - 1;
        let scrolls = vec![0.0; locations.len()];
        Ok(Self {
            entries: locations,
            scrolls,
            cursor,
            capacity,
        })
    }
}
