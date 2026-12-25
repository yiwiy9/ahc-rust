// 既存の ConstructiveState 向け。lite では scripts/beam.sh --edge を使う。
// State に PartialEq を derive し、impl edge_beam::Reversible for State に
// fn undo(&mut self, input: &Input, action: &Action) を実装する。
// main: let state = edge_beam::solve_edge_beam(&input, State::new(&input), 100);
mod edge_beam {
    #[allow(dead_code)]
    pub mod zobrist {
        include!("../framework/zobrist.rs");
    }
    include!("../framework/edge_beam.rs");
}
