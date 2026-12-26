#[allow(dead_code)]
mod problem {
    include!("problem.rs");
}

mod constructive_state {
    include!("state.rs");

    impl ConstructiveState for State {
        include!("steps.rs");
    }
}

// 最初はこれで動く。高速化・検算・undo の例は samples/complete/greedy.rs にある。
include!("engine.rs");
