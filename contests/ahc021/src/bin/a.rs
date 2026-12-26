// AI-assisted template source:
// https://github.com/yiwiy9/ahc-rust/tree/main/templates
// AHC_SINGLE_FILE_TEMPLATE_V1
// 冒頭の3行は残す。手順書は docs/contest-day.md。下は intro-heuristics A の例。
// この1枚を上から編集する。まず入出力 → 1手と状態 → 候補 → 更新 → 評価。
// 貪欲が動いたら ./scripts/beam.sh a 30 で別の1枚に複製できる。
// ビーム版の幅と重複排除を変えるときは mod beam_config を検索する。

fn main() {
    let input = read_input();
    let state = solve_greedy(&input, State::new(&input));
    let output = state.into_output();
    print_answer(&output);
}
#[allow(dead_code)]
mod problem {
    use proconio::input;

    use crate::constructive_state;

    // 【変更1　入出力】問題文から Input と答え全体の Output を決め、読み書きを合わせる。
    // 例では毎日の開催種別を選ぶ。ここではまだ1手の単位を決めなくてよい。
    pub const N: usize = 30;
    pub const BALL_CNT: usize = 465;

    // 入力はmainで一つだけ持ち、探索へ&Inputで渡す。Stateにコピーしない。
    #[derive(Debug)]
    pub struct Input {
        pub b: Vec<Vec<usize>>,
    }

    // 文字列化はprint_answerだけで行う。内部では問題に合う型で解を持つ。
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Output {
        pub actions: Vec<constructive_state::Action>, // 各日に開催する種類。内部では0-indexed。
    }

    pub fn read_input() -> Input {
        let mut b = vec![];
        for i in 1..=N {
            input! {
                b_i: [usize; i],
            }
            b.push(b_i);
        }
        Input { b }
    }

    pub fn print_answer(output: &Output) {
        println!("{}", output.actions.len());
        for action in &output.actions {
            println!("{} {} {} {}", action.x1, action.y1, action.x2, action.y2);
            // 提出形式は1-indexed。
        }
    }
}

mod constructive_state {
    use crate::framework::constructive::ConstructiveState;
    use crate::problem::*;

    // 【変更2　1手と状態】貪欲のループで「今回どれを選ぶ？」の答えが Action。
    // 1手は出力の1行でも、まとめて決める複数の操作でもよい。
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Action {
        pub x1: usize,
        pub y1: usize,
        pub x2: usize,
        pub y2: usize,
    }

    // 次の判断まで持ち越す変数と、最後に出力する答えを入れる。入力は &Input で共有する。
    // 貪欲と通常ビームには State と Action の Clone が必要。PartialEq は差分ビーム用。
    #[derive(Debug, Clone, PartialEq)]
    pub struct State {
        pub output: Output,
        pub field: Vec<Vec<usize>>,
        pub positions: [(usize, usize); BALL_CNT],
        pub current_target: usize,
        pub value: i64,
    }

    impl State {
        pub fn new(input: &Input) -> Self {
            let mut positions = [(0, 0); BALL_CNT];
            for x in 0..N {
                for y in 0..=x {
                    positions[input.b[x][y]] = (x, y);
                }
            }

            Self {
                output: Output {
                    actions: Vec::new(),
                },
                field: input.b.clone(),
                positions,
                current_target: 0,
                value: 0,
            }
        }

        pub fn into_output(self) -> Output {
            self.output
        }

        // 自作の補助関数はここに追加
        fn can_move_left(&self, x: usize, y: usize) -> bool {
            x > 0 && y > 0 && self.field[x - 1][y - 1] > self.field[x][y]
        }

        fn can_move_right(&self, x: usize, y: usize) -> bool {
            x > 0 && y < x && self.field[x - 1][y] > self.field[x][y]
        }

        fn swap(&mut self, action: &Action) {
            let b1 = self.field[action.x1][action.y1];
            let b2 = self.field[action.x2][action.y2];
            self.field[action.x1][action.y1] = b2;
            self.field[action.x2][action.y2] = b1;
            self.positions[b2] = (action.x1, action.y1);
            self.positions[b1] = (action.x2, action.y2);
        }

        fn get_next_target(&self, current: usize) -> usize {
            let mut next_target = current;
            while next_target < BALL_CNT {
                let (x, y) = self.positions[next_target];
                if self.can_move_left(x, y) || self.can_move_right(x, y) {
                    return next_target;
                } else {
                    next_target += 1;
                }
            }
            next_target
        }
    }

    impl ConstructiveState for State {
        type Input = Input;
        type Action = Action;

        // ここで終了できるか。true ならもう候補は聞かれない。
        fn is_complete(&self, _input: &Input) -> bool {
            self.current_target == BALL_CNT
        }

        // 【変更3　候補】次に試す手を返す。未完なら最低1つ。最初は1候補でもよい。
        // 貪欲は評価が最大の手を選ぶ。同点なら先頭を採るので順序もここで決める。
        fn legal_actions(&self, _input: &Input) -> Vec<Action> {
            let (x1, y1) = self.positions[self.current_target];

            let mut actions = vec![];
            if self.can_move_left(x1, y1) {
                actions.push(Action {
                    x1,
                    y1,
                    x2: x1 - 1,
                    y2: y1 - 1,
                })
            }
            if self.can_move_right(x1, y1) {
                actions.push(Action {
                    x1,
                    y1,
                    x2: x1 - 1,
                    y2: y1,
                })
            }

            actions
        }

        // 【変更4　更新】選んだ1手を反映する。答えの記録もここで行う。
        fn advance(&mut self, _input: &Input, action: &Action) {
            self.output.actions.push(*action);
            self.swap(action);
            self.current_target = self.get_next_target(self.current_target);
            self.value += 1;
        }

        // 【変更5　評価】今の状態全体に点を付ける。大きいほどよい。最小化なら -cost など。
        fn evaluated_value(&self, _input: &Input) -> i64 {
            self.value
        }
    }
}

// 最初はこれで動く。高速化・検算・undo の例は samples/complete/greedy.rs にある。
// ここから共通処理。貪欲を試すときはここまでの編集でよい。
use constructive_state::State;
#[allow(unused_imports)]
use framework::constructive::solve_greedy;
use problem::{print_answer, read_input};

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

        /// 採用済みの完成解は最良の1件を別に保管する。次の層では未完成の状態だけを展開する。
        /// 各層は評価順なので、最初の完成解がその層で最良。同点なら先に完成した方を残す。
        pub(crate) fn take_finished<T>(
            beam: &mut Vec<T>,
            best: &mut Option<T>,
            complete: impl Fn(&T) -> bool,
            value: impl Fn(&T) -> i64,
        ) {
            if let Some(i) = beam.iter().position(&complete) {
                let finished = beam.remove(i);
                if best
                    .as_ref()
                    .is_none_or(|old| value(&finished) > value(old))
                {
                    *best = Some(finished);
                }
                beam.retain(|s| !complete(s));
            }
        }

        /// Stateは保持せず、親・手・評価値だけで候補を比較する。
        pub(crate) struct ScoredAction<A> {
            pub parent: usize,
            pub action: A,
            pub value: i64,
            pub order: usize,
        }

        fn compare_actions<A>(
            left: &ScoredAction<A>,
            right: &ScoredAction<A>,
        ) -> std::cmp::Ordering {
            right
                .value
                .cmp(&left.value)
                .then(left.order.cmp(&right.order))
        }

        pub(crate) fn keep_best_actions<A>(candidates: &mut Vec<ScoredAction<A>>, width: usize) {
            if candidates.len() > width {
                candidates.select_nth_unstable_by(width, compare_actions);
                candidates.truncate(width);
            }
            // 同点では生成順を使い、候補の構造体サイズに依存する並びの変化を避ける。
            candidates.sort_unstable_by(compare_actions);
        }

        /// 同じ深さの全親をまとめ、評価順にキーごとの上限まで残す。
        /// 幅を満たしたら後続の候補を実体化しない。上限が幅以上なら従来の部分選択を使う。
        pub(crate) fn select_beam<'a, A, T, K: Eq + std::hash::Hash + 'a>(
            candidates: &'a mut Vec<ScoredAction<A>>,
            width: usize,
            max_per_key: usize,
            mut materialize: impl FnMut(ScoredAction<A>) -> (T, K) + 'a,
        ) -> impl Iterator<Item = T> + 'a {
            assert!(max_per_key > 0, "MAX_PER_HASH は1以上を指定してください");
            let mut counts = if max_per_key < width {
                // 上位 width 件を先に切り取ると、重複の分だけ枠が空く。
                candidates.sort_unstable_by(compare_actions);
                Some(std::collections::HashMap::with_capacity(
                    width.min(candidates.len()),
                ))
            } else {
                keep_best_actions(candidates, width);
                None
            };
            candidates
                .drain(..)
                .filter_map(move |candidate| {
                    let (item, key) = materialize(candidate);
                    if let Some(counts) = &mut counts {
                        let used = counts.entry(key).or_insert(0usize);
                        if *used >= max_per_key {
                            return None;
                        }
                        *used += 1;
                    }
                    Some(item)
                })
                .take(width)
        }
    }
}
