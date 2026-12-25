include!("lite_config.rs");

// greedy(...) を search_beam(...) に変更。actions は手順だけを返す。
fn search_beam(input: &Input, turns: usize, state: State) -> Vec<Action> {
    use beam_config::{MAX_PER_HASH, WIDTH};
    let initial = PathState {
        state,
        turns,
        actions: vec![],
        value: 0,
    };
    if let Some(hash) = beam_config::ACTIVE_HASH {
        beam::solve_beam_by_key(input, initial, WIDTH, MAX_PER_HASH, |p| hash(&p.state)).actions
    } else {
        beam::solve_beam(input, initial, WIDTH).actions
    }
}
include!("lite_adapter.rs");
mod beam {
    include!("../framework/beam.rs");
}
