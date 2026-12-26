//! The cell graph — the topology of cells.

use crate::cell::{Cell, CellId};
use heapless::Vec;

pub const MAX_CELLS: usize = 1024;

#[derive(Debug)]
pub struct CellGraph {
    cells: Vec<Cell, MAX_CELLS>,
}

impl Default for CellGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl CellGraph {
    pub const fn new() -> Self {
        Self { cells: Vec::new() }
    }

    pub fn add_cell(&mut self, id: CellId) -> Result<(), &'static str> {
        if self.cells.iter().any(|c| c.id == id) {
            return Err("cell already exists");
        }
        self.cells.push(Cell::new(id)).map_err(|_| "graph full")
    }

    pub fn cell(&self, id: CellId) -> Option<&Cell> {
        self.cells.iter().find(|c| c.id == id)
    }

    pub fn cell_mut(&mut self, id: CellId) -> Option<&mut Cell> {
        self.cells.iter_mut().find(|c| c.id == id)
    }

    pub fn tick_all(&mut self) {
        for c in self.cells.iter_mut() {
            c.advance_tick();
        }
    }

    pub fn len(&self) -> usize {
        self.cells.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }
}
