// AI-assisted template source:
// https://github.com/yiwiy9/ahc-rust/tree/main/templates
// intro-heuristicsで動く完成例。自分の解を育てる場合はsamples/local_search_rebuild.rsの追加部分だけを使う。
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
// このファイル全体を複製先の末尾へ貼る。state内のMoveが問題固有の変更箇所。
// mainの冒頭に let started_at = std::time::Instant::now(); を追加。
// 貪欲で作ったoutputの後、print_answerの前に次を追加:
// let output = local_search_rebuild::improve(&input, output, started_at);
// この例はintro用の近傍。別の問題ではstateの表現・近傍・評価を変更する。
// intro の評価と制約。自分の問題で使う関数に置き換える。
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

#[allow(dead_code)]
mod local_search_rebuild {
    pub mod engine {
        use std::time::{Duration, Instant};

        use rand::Rng;

        /// 問題固有の解・スコア・近傍操作を、探索ループから分離する。
        pub trait LocalSearchState: Clone + std::fmt::Debug + PartialEq {
            type Input;
            type Move: Clone;

            /// 探索内部の値。貪欲やビームと同様に「大きいほどよい」にそろえる。
            fn evaluated_value(&self, input: &Self::Input) -> i64;
            fn propose_move<R: Rng + ?Sized>(
                &self,
                input: &Self::Input,
                rng: &mut R,
            ) -> Option<Self::Move>;
            fn apply_move(&mut self, input: &Self::Input, movement: &Self::Move);
            fn undo_move(&mut self, input: &Self::Input, movement: &Self::Move);
            fn debug_validate(&self, _input: &Self::Input) {}
        }

        #[derive(Debug, Clone, Copy)]
        pub enum Acceptance {
            HillClimbing,
            SimulatedAnnealing {
                start_temperature: f64,
                end_temperature: f64,
            },
        }

        /// 本番は時間、再現テストはAHC_ITERATIONS環境変数による固定反復を使える。
        #[derive(Debug, Clone)]
        pub struct SearchBudget {
            started_at: Instant,
            time_limit: Duration,
            iteration_limit: Option<u64>,
        }

        impl SearchBudget {
            /// main冒頭で作ると、入力・初期解生成を含む全体時間から探索残量を判断できる。
            pub fn from_env(started_at: Instant, time_limit: Duration) -> Self {
                let iteration_limit = std::env::var("AHC_ITERATIONS")
                    .ok()
                    .and_then(|value| value.parse().ok());
                Self {
                    started_at,
                    time_limit,
                    iteration_limit,
                }
            }

            fn progress(&self, iteration: u64) -> f64 {
                if let Some(limit) = self.iteration_limit {
                    return (iteration as f64 / limit.max(1) as f64).clamp(0.0, 1.0);
                }
                (self.started_at.elapsed().as_secs_f64() / self.time_limit.as_secs_f64())
                    .clamp(0.0, 1.0)
            }

            fn has_next(&self, iteration: u64) -> bool {
                if let Some(limit) = self.iteration_limit {
                    iteration < limit
                } else {
                    self.started_at.elapsed() < self.time_limit
                }
            }
        }

        /// 山登りと焼きなましの共通ループ。問題ごとの差はLocalSearchStateへ閉じ込める。
        pub fn optimize<S, R>(
            input: &S::Input,
            mut current: S,
            acceptance: Acceptance,
            budget: SearchBudget,
            rng: &mut R,
        ) -> S
        where
            S: LocalSearchState,
            R: Rng + ?Sized,
        {
            let mut best = current.clone();
            let mut current_value = current.evaluated_value(input);
            let mut best_value = current_value;
            let mut iteration = 0;
            let collect_deltas = std::env::var_os("AHC_SAMPLE_DELTAS").is_some();
            let mut bad_deltas = Vec::with_capacity(if collect_deltas { 10_000 } else { 0 });

            if let Acceptance::SimulatedAnnealing {
                start_temperature,
                end_temperature,
            } = acceptance
            {
                assert!(start_temperature > 0.0 && end_temperature > 0.0);
            }

            while budget.has_next(iteration) {
                let Some(movement) = current.propose_move(input, rng) else {
                    break;
                };
                #[cfg(debug_assertions)]
                let before_move = current.clone();
                current.apply_move(input, &movement);
                // 棄却する候補も検算する。debugでは速さより更新漏れの発見を優先する。
                #[cfg(debug_assertions)]
                current.debug_validate(input);
                let next_value = current.evaluated_value(input);
                let delta = next_value - current_value;
                if collect_deltas {
                    if delta < 0 && bad_deltas.len() < 10_000 {
                        bad_deltas.push(-delta);
                    }
                    current.undo_move(input, &movement);
                    #[cfg(debug_assertions)]
                    debug_assert_eq!(current, before_move, "apply_move + undo_move changed State");
                    iteration += 1;
                    continue;
                }
                let progress = budget.progress(iteration);
                let accepted = match acceptance {
                    Acceptance::HillClimbing => delta >= 0,
                    Acceptance::SimulatedAnnealing {
                        start_temperature,
                        end_temperature,
                    } => {
                        let temperature =
                            start_temperature.powf(1.0 - progress) * end_temperature.powf(progress);
                        delta >= 0 || rng.random::<f64>() < (delta as f64 / temperature).exp()
                    }
                };

                if accepted {
                    current_value = next_value;
                    if current_value > best_value {
                        best = current.clone();
                        best_value = current_value;
                    }
                } else {
                    current.undo_move(input, &movement);
                    #[cfg(debug_assertions)]
                    debug_assert_eq!(current, before_move, "apply_move + undo_move changed State");
                }

                #[cfg(debug_assertions)]
                if iteration % 100 == 0 {
                    current.debug_validate(input);
                }
                iteration += 1;
            }

            #[cfg(debug_assertions)]
            best.debug_validate(input);
            if collect_deltas {
                print_delta_stats(&mut bad_deltas);
            }
            best
        }

        fn print_delta_stats(values: &mut [i64]) {
            if values.is_empty() {
                eprintln!("AHC_DELTA_SAMPLES count=0");
                return;
            }
            values.sort_unstable();
            let median = values[values.len() / 2];
            let p90 = values[values.len() * 9 / 10];
            eprintln!(
        "AHC_DELTA_SAMPLES count={} median={} p90={} start_candidates=[{:.1},{:.1},{:.1}] end_candidates=[{:.2},{:.2},{:.2}]",
        values.len(),
        median,
        p90,
        median as f64,
        median as f64 * 2.0,
        median as f64 * 5.0,
        median as f64 * 0.005,
        median as f64 * 0.02,
        median as f64 * 0.1,
    );
        }
    }
    mod state {
        use super::engine::LocalSearchState;
        // 【変更: 型と評価関数】自作のInput・Output・Action等に合わせ、不要なimportは削除する。
        use crate::checks::{calculate_value, validate_output};
        use crate::constructive_state::{Action, State as Construction};
        use crate::framework::constructive::ConstructiveState;
        use crate::problem::{Input, Output, TYPES};
        use rand::Rng;

        // 【再構築型の変更箇所】各日に「評価上位何番目を選ぶか」をパラメータにする。
        // 前の日を変えると後日の順位も変わるので、変更後は構築処理をやり直す。
        // 新しい問題では、Parametersとconstruct_outputを自分の表現へ置き換える。
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct Parameters {
            ranks: Vec<usize>,
        }

        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct State {
            parameters: Parameters,
            output: Output,
            value: i64,
        }

        #[derive(Debug, Clone)]
        pub struct Move {
            day: usize,
            before: usize,
            after: usize,
        }

        fn ranked_actions(input: &Input, state: &Construction) -> Vec<Action> {
            // 【変更: 候補の順位付け】intro固有のAction.contestを使う。自作Actionへ変更する。
            // 別のconstruct_outputへ置き換えてこの関数が不要になったら、関数ごと削除する。
            let mut actions = state.legal_actions(input);
            actions.sort_by_cached_key(|action| {
                (
                    std::cmp::Reverse(state.evaluated_value_after(input, action)),
                    action.contest,
                )
            });
            actions
        }

        fn construct_output(input: &Input, parameters: &Parameters) -> Output {
            // 【変更: 再構築】Parametersから合法な完成解を作る、自分の構築処理へ置き換える。
            let mut state = Construction::new(input);
            for &rank in &parameters.ranks {
                let actions = ranked_actions(input, &state);
                state.advance(input, &actions[rank]);
            }
            state.into_output()
        }

        impl State {
            pub fn new(input: &Input, initial: Output) -> Self {
                // 初期解を同じ構築手順で再現する順位列へ変換する。
                let mut construction = Construction::new(input);
                let mut ranks = Vec::with_capacity(input.days);
                for &contest in &initial.schedule {
                    let actions = ranked_actions(input, &construction);
                    let rank = actions
                        .iter()
                        .position(|action| action.contest == contest)
                        .unwrap();
                    ranks.push(rank);
                    construction.advance(input, &actions[rank]);
                }
                let mut state = Self {
                    parameters: Parameters { ranks },
                    output: initial,
                    value: 0,
                };
                state.rebuild(input);
                state
            }

            // Outputと評価は必ず同時に作り直す。派生データだけの更新を避ける。
            fn rebuild(&mut self, input: &Input) {
                self.output = construct_output(input, &self.parameters);
                self.value = calculate_value(input, &self.output);
            }
            pub fn into_output(self) -> Output {
                self.output
            }
        }

        impl LocalSearchState for State {
            type Input = Input;
            type Move = Move;
            fn evaluated_value(&self, _input: &Input) -> i64 {
                self.value
            }
            fn propose_move<R: Rng + ?Sized>(&self, _input: &Input, rng: &mut R) -> Option<Move> {
                // 【変更: 近傍生成】自分のParametersに対する変更前後の値を作る。
                if self.parameters.ranks.is_empty() {
                    return None;
                }
                let day = rng.random_range(0..self.parameters.ranks.len());
                let before = self.parameters.ranks[day];
                let after = (before + rng.random_range(1..TYPES)) % TYPES;
                Some(Move { day, before, after })
            }
            fn apply_move(&mut self, input: &Input, movement: &Move) {
                // 【変更: 適用】Parametersを変更したら、必ず出力と評価も作り直す。
                self.parameters.ranks[movement.day] = movement.after;
                self.rebuild(input);
            }
            fn undo_move(&mut self, input: &Input, movement: &Move) {
                // 【変更: 取り消し】Parametersを戻してから、同じ経路で再構築する。
                self.parameters.ranks[movement.day] = movement.before;
                self.rebuild(input);
            }
            fn debug_validate(&self, input: &Input) {
                validate_output(input, &self.output).expect("invalid rebuilt output");
                let mut rebuilt = self.clone();
                rebuilt.rebuild(input);
                debug_assert_eq!(
                    *self, rebuilt,
                    "parameters, output and evaluation must agree"
                );
            }
        }
    }

    pub fn improve(
        input: &crate::problem::Input,
        initial_output: crate::problem::Output,
        started_at: std::time::Instant,
    ) -> crate::problem::Output {
        use rand::SeedableRng;
        let initial = state::State::new(input, initial_output);
        // 【時間】入力・初期解生成も含む。実行環境に合わせて余裕を持たせる。
        let budget =
            engine::SearchBudget::from_env(started_at, std::time::Duration::from_millis(1_800));
        let mut rng = rand_pcg::Pcg64Mcg::seed_from_u64(42);
        // 【採否】山登りは engine::Acceptance::HillClimbing に変更する。
        // 温度は1近傍の改悪幅に合わせる。下記はintro用の例。
        let acceptance = engine::Acceptance::SimulatedAnnealing {
            start_temperature: 2_000.0,
            end_temperature: 10.0,
        };
        engine::optimize(input, initial, acceptance, budget, &mut rng).into_output()
    }
}

fn main() {
    let started_at = std::time::Instant::now();
    let input = read_input();
    let state = solve_greedy(&input, State::new(&input));
    let output = state.into_output();
    let output = local_search_rebuild::improve(&input, output, started_at);
    #[cfg(debug_assertions)]
    checks::validate_output(&input, &output).expect("invalid output");
    print_answer(&output);
}
