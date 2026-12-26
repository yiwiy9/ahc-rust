#[allow(dead_code)]
mod problem {
    include!("problem.rs");
}

mod constructive_state {
    include!("constructive_state.rs");
}

// intro の検算例。出力の制約を確認し、途中の評価値を素直に再計算する。
#[allow(dead_code)]
mod checks {
    include!("checks.rs");
}

include!("engine.rs");
