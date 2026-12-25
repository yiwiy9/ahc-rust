include!("lite_config.rs");

// greedy(...) を search_edge(...) に変更。undo は apply の逆操作。
fn search_edge(input: &Input, turns: usize, state: State) -> Vec<Action> {
    use beam_config::{MAX_PER_HASH, WIDTH};
    let initial = PathState {
        state,
        turns,
        actions: vec![],
        value: 0,
    };
    if let Some(hash) = beam_config::ACTIVE_HASH {
        edge_beam::solve_edge_beam_by_key(input, initial, WIDTH, MAX_PER_HASH, |p| hash(&p.state))
            .actions
    } else {
        edge_beam::solve_edge_beam(input, initial, WIDTH).actions
    }
}
impl edge_beam::Reversible for PathState {
    fn undo(&mut self, input: &Input, (gain, action): &Self::Action) {
        self.actions.pop().unwrap();
        self.value -= gain;
        undo(input, self.actions.len(), &mut self.state, action);
    }
}
#[derive(PartialEq)]
include!("lite_adapter.rs");
mod edge_beam {
    include!("../framework/edge_beam.rs");
}
