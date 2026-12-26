// ここから共通処理。貪欲を試すときはここまでの編集でよい。
use constructive_state::State;
#[allow(unused_imports)]
use framework::constructive::solve_greedy;
use problem::{print_answer, read_input};

#[allow(dead_code)]
mod framework {
    pub mod constructive {
        include!("framework/constructive.rs");
    }
}
