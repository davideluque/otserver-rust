//! The numbers that shape a search.

/// Costs and limits for [`find_path`](crate::find_path).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SearchRules {
    /// Cost of a step north, east, south or west.
    pub straight_cost: u32,
    /// Cost of a diagonal step. More than two straight steps, so a walker
    /// only cuts a corner when going around is longer still.
    pub diagonal_cost: u32,
    /// Give up after expanding this many positions. `None` searches until the
    /// grid is exhausted.
    pub max_expanded: Option<usize>,
    /// Give up after discovering this many positions. `None` is no limit.
    pub max_discovered: Option<usize>,
}

impl SearchRules {
    /// The rules to use unless a caller has to match a particular protocol
    /// version: the search is limited only by the size of the grid it is given.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            straight_cost: 10,
            diagonal_cost: 25,
            max_expanded: None,
            max_discovered: None,
        }
    }

    /// Rules that reproduce the routes of the Tibia 7.6 Open Tibia server.
    ///
    /// That server stops after expanding 100 positions and keeps at most 512
    /// in memory, so it reports "no path" for routes [`SearchRules::new`]
    /// would find. Use this only while a 7.6 server must behave exactly as
    /// before, for example when comparing this crate with the code it replaces.
    #[must_use]
    pub const fn tibia_7_6() -> Self {
        Self {
            max_expanded: Some(100),
            max_discovered: Some(512),
            ..Self::new()
        }
    }
}

impl Default for SearchRules {
    fn default() -> Self {
        Self::new()
    }
}
