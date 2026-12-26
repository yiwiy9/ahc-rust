// ./scripts/beam.sh で差分版を作るときに追加される。全経路の手数が同じ場合に使う。
include!("beam_config.rs");

fn search_edge(input: &problem::Input, state: State) -> State {
    use beam_config::{MAX_PER_HASH, WIDTH};
    if let Some(hash) = beam_config::ACTIVE_HASH {
        edge_beam::solve_edge_beam_by_key(input, state, WIDTH, MAX_PER_HASH, hash)
    } else {
        edge_beam::solve_edge_beam(input, state, WIDTH)
    }
}

impl edge_beam::Reversible for State {
    fn undo(&mut self, input: &Self::Input, action: &Self::Action) {
        State::undo(self, input, action);
    }
}

mod edge_beam {
    #[allow(unused_imports)]
    pub(crate) use crate::zobrist;
    include!("../framework/edge_beam.rs");
}
