// main の greedy(...) を search_beam(...) に変更。actions は手順だけを返す。
fn search_beam(input: &Input, turns: usize, state: State) -> Vec<Action> {
    const WIDTH: usize = 100;
    let initial = PathState {
        state,
        turns,
        actions: vec![],
        value: 0,
    };
    beam::solve_beam(input, initial, WIDTH).actions
}
include!("lite_adapter.rs");
mod beam {
    include!("../framework/beam.rs");
}
