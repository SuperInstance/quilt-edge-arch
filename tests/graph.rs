use quilt_edge_arch::{CellGraph, CellId, CellState};

#[test]
fn default_graph_is_empty() {
    let graph = CellGraph::default();
    assert!(graph.is_empty());
    assert_eq!(graph.len(), 0);
}

#[test]
fn default_and_new_are_equivalent() {
    let a = CellGraph::default();
    let b = CellGraph::new();
    assert_eq!(a.len(), b.len());
    assert_eq!(a.is_empty(), b.is_empty());
}

#[test]
fn add_cell_appends_and_rejects_duplicates() {
    let mut graph = CellGraph::default();
    assert!(graph.add_cell(CellId(1)).is_ok());
    assert_eq!(
        graph.add_cell(CellId(1)),
        Err("cell already exists"),
        "duplicate cell must be rejected"
    );
    assert_eq!(graph.len(), 1);
}

#[test]
fn cell_lookup_returns_the_stored_cell() {
    let mut graph = CellGraph::default();
    graph.add_cell(CellId(7)).unwrap();
    let cell = graph.cell(CellId(7)).expect("cell must be found");
    assert_eq!(cell.id, CellId(7));
    assert_eq!(cell.state, CellState::Alive);
    assert!(graph.cell(CellId(8)).is_none());
}

#[test]
fn tick_all_advances_every_cell() {
    let mut graph = CellGraph::default();
    graph.add_cell(CellId(1)).unwrap();
    graph.add_cell(CellId(2)).unwrap();
    graph.tick_all();
    assert_eq!(graph.cell(CellId(1)).unwrap().tick, 1);
    assert_eq!(graph.cell(CellId(2)).unwrap().tick, 1);
}
