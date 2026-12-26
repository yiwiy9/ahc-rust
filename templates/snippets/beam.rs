// ./scripts/beam.sh がこの部分を追加して、solve_greedy を search_beam に替える。
include!("beam_config.rs");

#[allow(dead_code)]
fn search_beam(input: &problem::Input, state: State) -> State {
    use beam_config::{MAX_PER_HASH, WIDTH};
    if let Some(hash) = beam_config::ACTIVE_HASH {
        beam::solve_beam_by_key(input, state, WIDTH, MAX_PER_HASH, hash)
    } else {
        beam::solve_beam(input, state, WIDTH)
    }
}

mod beam {
    #[allow(unused_imports)]
    pub(crate) use crate::zobrist;
    include!("../framework/beam.rs");
}
