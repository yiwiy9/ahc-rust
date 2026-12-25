// AI-assisted template source:
// https://github.com/yiwiy9/ahc-rust/tree/main/templates
// AHC_SINGLE_FILE_TEMPLATE_V1
// 動く例: intro-heuristics A。新しい問題では「変更1〜6」を置き換える。
// 一つの解法はこの一枚で完結する。探索関数も自由に編集してよい。
// 以下の入出力・State・探索は、生成後のa.rs内で直接編集できる。
// build/runで生成元から上書きしない。
#[allow(dead_code)]
mod problem {
    use proconio::{input, marker::Chars};

    // 【変更1: 入出力】動く例としてintro-heuristics Aの「毎日のコンテスト選択」を使う。
    // 新しい問題では、この定数・Input・Output・読み書き・得点計算を置き換える。
    pub const N: usize = 30;

    // 入力はmainで一つだけ持ち、探索へ&Inputで渡す。Stateにコピーしない。
    #[derive(Debug)]
    pub struct Input {
        pub s: Vec<Vec<char>>,
    }

    // 文字列化はprint_answerだけで行う。内部では問題に合う型で解を持つ。
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Output {
        pub dk: Vec<(usize, usize)>, // 各日に開催する種類。内部では0-indexed。
    }

    pub fn read_input() -> Input {
        input! {
            _n: usize,
            s: [Chars; N],
        }
        Input { s }
    }

    pub fn print_answer(output: &Output) {
        for &(d, k) in &output.dk {
            println!("{} {}", d, k);
        }
    }

    pub fn validate_output(_input: &Input, _output: &Output) -> Result<(), String> {
        Ok(())
    }

    // // 探索用の生の満足度。途中までのscheduleも計算できる。
    // // 公式得点は0で丸められるので、探索では丸める前の値を比較する。
    // pub fn calculate_value(input: &Input, output: &Output) -> i64 {
    //     let mut last_held = [0; TYPES];
    //     let mut value = 0;
    //     for (index, &contest) in output.schedule.iter().enumerate() {
    //         let day = index + 1;
    //         value += input.satisfaction[index][contest];
    //         last_held[contest] = day;
    //         for (kind, &last) in last_held.iter().enumerate() {
    //             value -= input.decay[kind] * (day - last) as i64;
    //         }
    //     }
    //     value
    // }

    // // 公式toolsと同じ得点。提出用の完成解を検算するときに使う。
    // pub fn calculate_score(input: &Input, output: &Output) -> i64 {
    //     (1_000_000 + calculate_value(input, output)).max(0)
    // }
}
#[allow(dead_code)]
mod framework {
    pub mod constructive {
        /// 貪欲・乱択・ビームサーチが共通で使う、構築型問題の最小インターフェース。
        pub trait ConstructiveState: Clone {
            /// 入力は探索全体で共有し、Stateのcloneでは複製しない。
            type Input;
            type Action: Clone;

            fn is_complete(&self, input: &Self::Input) -> bool;
            fn legal_actions(&self, input: &Self::Input) -> Vec<Self::Action>;
            fn advance(&mut self, input: &Self::Input, action: &Self::Action);
            fn evaluated_value(&self, input: &Self::Input) -> i64;

            /// advance後の評価値。履歴をコピーせず計算できる場合は上書きする。
            /// 未実装なら、従来どおりcloneして評価するので既存のStateも使える。
            /// 既定実装を使う場合、advanceからこのメソッドを呼ばないこと（再帰になる）。
            fn evaluated_value_after(&self, input: &Self::Input, action: &Self::Action) -> i64 {
                let mut next = self.clone();
                next.advance(input, action);
                next.evaluated_value(input)
            }

            fn debug_validate(&self, _input: &Self::Input) {}
        }

        /// 軽量評価の更新漏れも、採用・棄却にかかわらずdebugで検出する。
        pub(crate) fn evaluate_action<S: ConstructiveState>(
            input: &S::Input,
            state: &S,
            action: &S::Action,
        ) -> i64 {
            let value = state.evaluated_value_after(input, action);
            #[cfg(debug_assertions)]
            {
                let mut next = state.clone();
                next.advance(input, action);
                next.debug_validate(input);
                assert_eq!(
                    value,
                    next.evaluated_value(input),
                    "evaluated_value_after must match advance + evaluated_value"
                );
            }
            value
        }

        /// Stateは保持せず、親・手・評価値だけで候補を比較する。
        pub(crate) struct ScoredAction<A> {
            pub parent: usize,
            pub action: A,
            pub value: i64,
            pub order: usize,
        }

        pub(crate) fn keep_best_actions<A>(candidates: &mut Vec<ScoredAction<A>>, width: usize) {
            let compare = |left: &ScoredAction<A>, right: &ScoredAction<A>| {
                right
                    .value
                    .cmp(&left.value)
                    .then(left.order.cmp(&right.order))
            };
            if candidates.len() > width {
                candidates.select_nth_unstable_by(width, compare);
                candidates.truncate(width);
            }
            // 同点では生成順を使い、候補の構造体サイズに依存する並びの変化を避ける。
            candidates.sort_unstable_by(compare);
        }

        /// 各手で、進めた後の評価値が最大になる合法手を選ぶ。
        /// evaluated_value_afterを実装すれば、候補の評価でStateをコピーしない。
        pub fn solve_greedy<S: ConstructiveState>(input: &S::Input, mut state: S) -> S {
            while !state.is_complete(input) {
                let mut best = None;
                for action in state.legal_actions(input) {
                    let value = evaluate_action(input, &state, &action);
                    if best
                        .as_ref()
                        .is_none_or(|(best_value, _)| value > *best_value)
                    {
                        best = Some((value, action));
                    }
                }
                let (_, action) = best.expect("a non-complete state must have a legal action");
                state.advance(input, &action);
                #[cfg(debug_assertions)]
                state.debug_validate(input);
            }
            state
        }
    }
}
mod constructive_state {
    use crate::framework::constructive::ConstructiveState;
    use crate::problem::{Input, Output, N};

    // 【変更2: 構築状態】途中の解と、次の1手に必要なキャッシュだけを持つ。
    #[derive(Debug, Clone)]
    pub struct State {
        output: Output,
        field: [[bool; N]; N],
        value: i64,
        direction: usize,
    }

    // この例の1手は「次の日に開催する種類」。経路なら移動先などへ置き換える。
    #[derive(Debug, Clone)]
    pub struct Action {
        pub d: usize,
        pub k: usize,
        pub ij: (usize, usize),
        pub is_last: bool,
    }

    impl State {
        pub fn new(_input: &Input) -> Self {
            Self {
                output: Output { dk: Vec::new() },
                field: [[false; N]; N],
                value: 0,
                direction: 0,
            }
        }

        pub fn into_output(self) -> Output {
            self.output
        }

        // 【変更5: 評価】次の評価値だけを計算し、長い出力履歴をコピーしない。
        // advanceと軽量評価で共用する。最小化なら-costなど、大きいほどよい値にする。
        // traitのevaluated_value_afterを省略しても、状態更新はこの関数で独立して動く。
        fn value_after(&self, _input: &Input, action: &Action) -> i64 {
            // 方向を切り替えるだけの手ではマスを埋めない。
            self.value + i64::from(!action.is_last)
        }
    }

    impl ConstructiveState for State {
        type Input = Input;
        type Action = Action;

        fn is_complete(&self, _input: &Input) -> bool {
            self.direction == 4
        }

        // 【変更3: 候補】ここでは26種類すべて。重い問題では候補数も設計する。
        fn legal_actions(&self, input: &Input) -> Vec<Action> {
            let mut actions = vec![];
            for k in 0..N {
                match self.direction {
                    0 => {
                        let mut l = 0;
                        while l < N && !self.field[k][l] {
                            l += 1;
                        }
                        while l > 0 && input.s[k][l - 1] == 'o' {
                            actions.push(Action {
                                d: self.direction,
                                k,
                                ij: (k, l - 1),
                                is_last: false,
                            });
                            l -= 1;
                        }
                    }
                    1 => {
                        let mut l = (N - 1) as isize;
                        while l >= 0 && !self.field[k][l as usize] {
                            l -= 1;
                        }
                        while l < (N - 1) as isize && input.s[k][(l + 1) as usize] == 'o' {
                            actions.push(Action {
                                d: self.direction,
                                k,
                                ij: (k, (l + 1) as usize),
                                is_last: false,
                            });
                            l += 1;
                        }
                    }
                    2 => {
                        let mut l = 0;
                        while l < N && !self.field[l][k] {
                            l += 1;
                        }
                        while l > 0 && input.s[l - 1][k] == 'o' {
                            actions.push(Action {
                                d: self.direction,
                                k,
                                ij: (l - 1, k),
                                is_last: false,
                            });
                            l -= 1;
                        }
                    }
                    3 => {
                        let mut l = (N - 1) as isize;
                        while l >= 0 && !self.field[l as usize][k] {
                            l -= 1;
                        }
                        while l < (N - 1) as isize && input.s[(l + 1) as usize][k] == 'o' {
                            actions.push(Action {
                                d: self.direction,
                                k,
                                ij: ((l + 1) as usize, k),
                                is_last: false,
                            });
                            l += 1;
                        }
                    }
                    _ => unreachable!(),
                }
            }

            actions.push(Action {
                d: 0,
                k: 0,
                ij: (0, 0),
                is_last: true,
            });

            actions
        }

        // 【変更4: 更新】評価・出力・キャッシュを同じ1手で更新する。
        fn advance(&mut self, input: &Input, action: &Action) {
            if action.is_last {
                self.direction += 1;
                return;
            }
            self.value = self.value_after(input, action);
            self.output.dk.push((action.d, action.k));
            self.field[action.ij.0][action.ij.1] = true;
        }

        fn evaluated_value(&self, _input: &Input) -> i64 {
            self.value
        }

        // 軽量評価を使う場合の入口。評価式は上のvalue_afterにまとめる。
        // 省略時のtrait既定実装はclone→advance→evaluated_valueで検算できる。
        fn evaluated_value_after(&self, input: &Input, action: &Action) -> i64 {
            self.value_after(input, action)
        }

        // // debug実行では、差分評価と素直な全体再計算の一致を確認する。
        // fn debug_validate(&self, input: &Input) {
        //     debug_assert_eq!(self.value, calculate_value(input, &self.output));
        //     let mut last_held = [0; TYPES];
        //     for (index, &contest) in self.output.schedule.iter().enumerate() {
        //         last_held[contest] = index + 1;
        //     }
        //     debug_assert_eq!(self.last_held, last_held);
        // }
    }
}

use constructive_state::State;
#[allow(unused_imports)] // ビーム等の完成例でも同じbaseを使う。
use framework::constructive::solve_greedy;
#[cfg(debug_assertions)]
use problem::validate_output;
use problem::{print_answer, read_input};

fn main() {
    let input = read_input();
    // 【変更6: 探索】まず貪欲。複製後にbeam等のサンプルを追加し、ここを変更する。
    let state = solve_greedy(&input, State::new(&input));
    let output = state.into_output();
    #[cfg(debug_assertions)]
    validate_output(&input, &output).expect("invalid output");
    print_answer(&output);
}
