use crate::framework::constructive::ConstructiveState;
use crate::problem::*;

// 【変更2　1手と状態】貪欲のループで「今回どれを選ぶ？」の答えが Action。
// 1手は出力の1行でも、まとめて決める複数の操作でもよい。
#[derive(Debug, Clone)]
pub struct Action {
    pub contest: usize,
}

// 次の判断まで持ち越す変数と、最後に出力する答えを入れる。入力は &Input で共有する。
// 貪欲と通常ビームには State と Action の Clone が必要。PartialEq は差分ビーム用。
#[derive(Debug, Clone, PartialEq)]
pub struct State {
    pub output: Output,
    pub last_held: [usize; TYPES],
    pub value: i64,
}

impl State {
    pub fn new(_input: &Input) -> Self {
        Self {
            output: Output {
                schedule: Vec::new(),
            },
            last_held: [0; TYPES],
            value: 0,
        }
    }

    pub fn into_output(self) -> Output {
        self.output
    }
}
