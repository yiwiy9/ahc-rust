// AI-assisted template source:
// https://github.com/yiwiy9/ahc-rust/tree/main/templates
// intro-heuristicsで動く完成例。自分の解を育てる場合はsamples/beam_fast.rsの追加部分だけを使う。
#[allow(dead_code)]
mod problem {
    use proconio::input;

    // 【変更1　入出力】問題文から Input と答え全体の Output を決め、読み書きを合わせる。
    // 例では毎日の開催種別を選ぶ。ここではまだ1手の単位を決めなくてよい。
    pub const TYPES: usize = 26;

    // 入力はmainで一つだけ持ち、探索へ&Inputで渡す。Stateにコピーしない。
    #[derive(Debug)]
    pub struct Input {
        pub days: usize,
        pub decay: Vec<i64>,
        pub satisfaction: Vec<Vec<i64>>,
    }

    // 文字列化はprint_answerだけで行う。内部では問題に合う型で解を持つ。
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Output {
        pub schedule: Vec<usize>, // 各日に開催する種類。内部では0-indexed。
    }

    pub fn read_input() -> Input {
        input! {
            days: usize,
            decay: [i64; TYPES],
            satisfaction: [[i64; TYPES]; days],
        }
        Input {
            days,
            decay,
            satisfaction,
        }
    }

    pub fn print_answer(output: &Output) {
        for &contest in &output.schedule {
            println!("{}", contest + 1); // 提出形式は1-indexed。
        }
    }
}

mod constructive_state {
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

    impl ConstructiveState for State {
        type Input = Input;
        type Action = Action;

        // ここで終了できるか。true ならもう候補は聞かれない。
        fn is_complete(&self, input: &Input) -> bool {
            self.output.schedule.len() == input.days
        }

        // 【変更3　候補】次に試す手を返す。未完なら最低1つ。最初は1候補でもよい。
        // 貪欲は評価が最大の手を選ぶ。同点なら先頭を採るので順序もここで決める。
        fn legal_actions(&self, _input: &Input) -> Vec<Action> {
            (0..TYPES).map(|contest| Action { contest }).collect()
        }

        // 【変更4　更新】選んだ1手を反映する。答えの記録もここで行う。
        fn advance(&mut self, input: &Input, action: &Action) {
            let i = self.output.schedule.len();
            self.output.schedule.push(action.contest);
            self.last_held[action.contest] = i + 1;
            self.value += input.satisfaction[i][action.contest];
            for k in 0..TYPES {
                self.value -= input.decay[k] * (i + 1 - self.last_held[k]) as i64;
            }
        }

        // 【変更5　評価】今の状態全体に点を付ける。大きいほどよい。最小化なら -cost など。
        fn evaluated_value(&self, _input: &Input) -> i64 {
            self.value
        }

        // 任意。省略時は clone → advance → evaluated_value で候補を比べる。
        // 高速化するときだけ、更新後と同じ値をコピーなしで計算する。
        fn evaluated_value_after(&self, input: &Input, action: &Action) -> i64 {
            self.value + self.gain(input, action)
        }

        // debug.sh で途中の状態を素直な再計算と照合する。
        fn debug_validate(&self, input: &Input) {
            if self.is_complete(input) {
                crate::checks::validate_output(input, &self.output).expect("invalid output");
            }
            debug_assert_eq!(
                self.value,
                crate::checks::calculate_value(input, &self.output)
            );
            let mut last_held = [0; TYPES];
            for (index, &contest) in self.output.schedule.iter().enumerate() {
                last_held[contest] = index + 1;
            }
            debug_assert_eq!(self.last_held, last_held);
        }
    }

    // 軽量評価と undo 用の補助関数。advance の前後の評価差を計算する。
    impl State {
        fn gain(&self, input: &Input, action: &Action) -> i64 {
            let i = self.output.schedule.len();
            let mut value = input.satisfaction[i][action.contest];
            for k in 0..TYPES {
                if k != action.contest {
                    value -= input.decay[k] * (i + 1 - self.last_held[k]) as i64;
                }
            }
            value
        }

        // 差分ビーム専用。通常ビームまでなら削除してよい。直前の状態を丸ごと復元する。
        #[allow(dead_code)]
        pub fn undo(&mut self, input: &Input, action: &Action) {
            let k = self.output.schedule.pop().unwrap();
            debug_assert_eq!(k, action.contest);
            self.last_held[k] = self
                .output
                .schedule
                .iter()
                .rposition(|&x| x == k)
                .map_or(0, |j| j + 1);
            self.value -= self.gain(input, action);
        }
    }
}

// intro の検算例。出力の制約を確認し、途中の評価値を素直に再計算する。
#[allow(dead_code)]
mod checks {
    use crate::problem::{Input, Output, TYPES};

    pub fn validate_output(input: &Input, output: &Output) -> Result<(), String> {
        if output.schedule.len() != input.days {
            return Err(format!(
                "expected {} days, got {}",
                input.days,
                output.schedule.len()
            ));
        }
        if output.schedule.iter().any(|&contest| contest >= TYPES) {
            return Err("contest type is out of range".to_string());
        }
        Ok(())
    }

    // 公式得点は0で丸められるので、探索では丸める前の値を比較する。
    pub fn calculate_value(input: &Input, output: &Output) -> i64 {
        let mut last_held = [0; TYPES];
        let mut value = 0;
        for (index, &contest) in output.schedule.iter().enumerate() {
            let day = index + 1;
            value += input.satisfaction[index][contest];
            last_held[contest] = day;
            for (kind, &last) in last_held.iter().enumerate() {
                value -= input.decay[kind] * (day - last) as i64;
            }
        }
        value
    }

    // 公式toolsと同じ得点。提出用の完成解を検算するときに使う。
    pub fn calculate_score(input: &Input, output: &Output) -> i64 {
        (1_000_000 + calculate_value(input, output)).max(0)
    }
}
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
// このファイル全体を複製先の末尾へ貼る。
// main: let state = beam_fast::solve_beam_fast(&input, State::new(&input), 100);
// 採用した手を履歴で持ち、最後に初期状態から再生する例。
// State自体に長い履歴があれば、採用状態のcloneは残る。
mod beam_fast {
    #[allow(dead_code)]
    pub mod zobrist {
        // (項目の番号, 値) ごとに固定の乱数を割り当て、選んだ項目の乱数を XOR する。
        // SplitMix64 の出力変換で必要な項目だけを計算する。乱数表の事前確保は不要。
        fn mix(x: u64) -> u64 {
            let x = x.wrapping_add(0x9e3779b97f4a7c15);
            let x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            let x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
            x ^ (x >> 31)
        }

        pub fn key(slot: usize, value: usize) -> u64 {
            mix(mix(slot as u64) ^ value as u64)
        }

        pub fn hash(values: &[usize]) -> u64 {
            values
                .iter()
                .enumerate()
                .fold(0, |h, (i, &v)| h ^ key(i, v))
        }

        // 1項目を old から new に変更する。取り消すときは old と new を逆にする。
        pub fn replace(hash: u64, slot: usize, old: usize, new: usize) -> u64 {
            hash ^ key(slot, old) ^ key(slot, new)
        }
    }
    use crate::framework::constructive::{
        evaluate_action, select_beam, take_finished, ConstructiveState, ScoredAction,
    };

    #[derive(Debug)]
    struct History<A> {
        parent: Option<usize>,
        action: Option<A>,
    }

    #[derive(Debug)]
    struct Candidate<S> {
        state: S,
        history_id: usize,
    }

    /// 親ポインタで手順を記録し、最良手順を初期状態から再生する版。
    /// 採用候補だけStateと履歴を作り、棄却した候補の履歴は保存しない。
    /// evaluated_value_afterを実装しなければ、評価用のStateのcloneは残る。
    /// 通常版より速いとは限らないので、Stateを軽量化した上で実測して選ぶ。
    pub fn solve_beam_fast<S: ConstructiveState>(
        input: &S::Input,
        initial: S,
        beam_width: usize,
    ) -> S {
        solve_beam_fast_by_key(input, initial, beam_width, beam_width, |_| ())
    }

    pub fn solve_beam_fast_by_key<S: ConstructiveState, K: Eq + std::hash::Hash>(
        input: &S::Input,
        initial: S,
        beam_width: usize,
        max_per_key: usize,
        key: impl Fn(&S) -> K,
    ) -> S {
        assert!(beam_width > 0);
        let mut history = vec![History {
            parent: None,
            action: None,
        }];
        let mut beam = vec![Candidate {
            state: initial.clone(),
            history_id: 0,
        }];

        let mut best = None;
        loop {
            take_finished(
                &mut beam,
                &mut best,
                |s| s.state.is_complete(input),
                |s| s.state.evaluated_value(input),
            );
            if beam.is_empty() {
                break;
            }
            let mut candidates = Vec::with_capacity(beam.len() * 8);
            for (parent, candidate) in beam.iter().enumerate() {
                let actions = candidate.state.legal_actions(input);
                assert!(
                    !actions.is_empty(),
                    "a non-complete state must have a legal action"
                );
                for action in actions {
                    let value = evaluate_action(input, &candidate.state, &action);
                    candidates.push(ScoredAction {
                        parent,
                        action,
                        value,
                        order: candidates.len(),
                    });
                }
            }
            let mut next_beam = Vec::with_capacity(beam_width.min(candidates.len()));
            let selected = select_beam(&mut candidates, beam_width, max_per_key, |candidate| {
                let parent = &beam[candidate.parent];
                let mut next = parent.state.clone();
                next.advance(input, &candidate.action);
                #[cfg(debug_assertions)]
                next.debug_validate(input);
                let hash = key(&next);
                ((next, parent.history_id, candidate.action), hash)
            });
            for (next, parent_id, action) in selected {
                let history_id = history.len();
                history.push(History {
                    parent: Some(parent_id),
                    action: Some(action),
                });
                next_beam.push(Candidate {
                    state: next,
                    history_id,
                });
            }
            beam = next_beam;
        }

        let best = best.unwrap();
        let mut reversed = Vec::new();
        let mut cursor = best.history_id;
        while let Some(parent) = history[cursor].parent {
            reversed.push(history[cursor].action.as_ref().unwrap().clone());
            cursor = parent;
        }

        let mut result = initial;
        for action in reversed.into_iter().rev() {
            result.advance(input, &action);
            #[cfg(debug_assertions)]
            result.debug_validate(input);
        }
        result
    }
}

fn main() {
    let input = read_input();
    let state = beam_fast::solve_beam_fast(&input, State::new(&input), 100);
    let output = state.into_output();
    #[cfg(debug_assertions)]
    checks::validate_output(&input, &output).expect("invalid output");
    print_answer(&output);
}
