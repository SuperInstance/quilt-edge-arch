//! The cell — the smallest reactive unit.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CellId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellState {
    /// Cell is alive and reactive
    Alive,
    /// Cell is sleeping (no TICK for a while)
    Sleeping,
    /// Cell is dead (FORGET-ed)
    Dead,
}

#[derive(Debug, Clone)]
pub struct Cell {
    pub id: CellId,
    pub state: CellState,
    /// TICK counter
    pub tick: u64,
}

impl Cell {
    pub const fn new(id: CellId) -> Self {
        Self {
            id,
            state: CellState::Alive,
            tick: 0,
        }
    }

    pub fn advance_tick(&mut self) {
        if self.state == CellState::Alive {
            self.tick = self.tick.wrapping_add(1);
        }
    }
}
