// ビームの設定。重複排除は任意。元の貪欲は変更しなくてよい。
#[allow(dead_code)]
mod beam_config {
    #[allow(unused_imports)]
    use super::zobrist;
    use super::State;

    pub const WIDTH: usize = 100;
    pub const DEDUP: bool = false;
    pub const MAX_PER_HASH: usize = 1; // 同じ深さ・同じキーで残す上限

    // DEDUP を true にするとき、None を自分の State に合わせて置き換える。
    // 通常版の例     Some(|s| zobrist::hash(&s.last_held[..3]))
    // 配列が State の例     Some(|s| zobrist::hash(&s[..3]))
    // 差分更新する例     Some(|s| s.hash)
    pub const STATE_HASH: Option<fn(&State) -> u64> = None;

    // 設定漏れはコンパイル時に検出する。
    pub const ACTIVE_HASH: Option<fn(&State) -> u64> = if DEDUP {
        assert!(MAX_PER_HASH > 0, "MAX_PER_HASH は1以上を指定してください");
        Some(STATE_HASH.expect("DEDUP を使うには STATE_HASH に Some(|s| ...) を指定してください"))
    } else {
        None
    };
}

#[allow(dead_code)]
mod zobrist {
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

// greedy(...) を search_beam(...) に変更。actions は手順だけを返す。
fn search_beam(input: &Input, turns: usize, state: State) -> Vec<Action> {
    use beam_config::{MAX_PER_HASH, WIDTH};
    let initial = PathState {
        state,
        turns,
        actions: vec![],
        value: 0,
    };
    if let Some(hash) = beam_config::ACTIVE_HASH {
        beam::solve_beam_by_key(input, initial, WIDTH, MAX_PER_HASH, |p| hash(&p.state)).actions
    } else {
        beam::solve_beam(input, initial, WIDTH).actions
    }
}
// lite の choices / apply を ConstructiveState につなぐ。得点は各手の増分の和。
#[derive(Clone)]
struct PathState {
    state: State,
    turns: usize,
    actions: Vec<Action>,
    value: i64,
}

impl framework::constructive::ConstructiveState for PathState {
    type Input = Input;
    type Action = (i64, Action);

    fn is_complete(&self, _: &Input) -> bool {
        self.actions.len() == self.turns
    }

    fn legal_actions(&self, input: &Input) -> Vec<Self::Action> {
        choices(input, self.actions.len(), &self.state)
    }

    fn advance(&mut self, input: &Input, (gain, action): &Self::Action) {
        apply(input, self.actions.len(), &mut self.state, action);
        self.value += gain;
        self.actions.push(action.clone());
    }

    fn evaluated_value(&self, _: &Input) -> i64 {
        self.value
    }

    fn evaluated_value_after(&self, _: &Input, (gain, _): &Self::Action) -> i64 {
        self.value + gain
    }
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
mod beam {
    use crate::framework::constructive::{
        evaluate_action, select_beam, take_finished, ConstructiveState, ScoredAction,
    };

    /// 親・手・評価値で上位を選び、採用候補だけStateをcloneするビームサーチ。
    /// 軽量なevaluated_value_afterを実装すると、評価時の履歴コピーも省ける。
    pub fn solve_beam<S: ConstructiveState>(input: &S::Input, initial: S, beam_width: usize) -> S {
        solve_beam_by_key(input, initial, beam_width, beam_width, |_| ())
    }

    /// key は1手進めた直後の状態を受け取る。同じキーは各深さで上位 max_per_key 件まで。
    pub fn solve_beam_by_key<S: ConstructiveState, K: Eq + std::hash::Hash>(
        input: &S::Input,
        initial: S,
        beam_width: usize,
        max_per_key: usize,
        key: impl Fn(&S) -> K,
    ) -> S {
        assert!(beam_width > 0);
        let mut beam = vec![initial];

        let mut best = None;
        loop {
            take_finished(
                &mut beam,
                &mut best,
                |s| s.is_complete(input),
                |s| s.evaluated_value(input),
            );
            if beam.is_empty() {
                break;
            }
            let mut candidates = Vec::with_capacity(beam.len() * 8);
            for (parent, state) in beam.iter().enumerate() {
                let actions = state.legal_actions(input);
                assert!(
                    !actions.is_empty(),
                    "a non-complete state must have a legal action"
                );
                for action in actions {
                    let value = evaluate_action(input, state, &action);
                    candidates.push(ScoredAction {
                        parent,
                        action,
                        value,
                        order: candidates.len(),
                    });
                }
            }
            let mut next_beam = Vec::with_capacity(beam_width.min(candidates.len()));
            next_beam.extend(select_beam(
                &mut candidates,
                beam_width,
                max_per_key,
                |candidate| {
                    let mut next = beam[candidate.parent].clone();
                    next.advance(input, &candidate.action);
                    #[cfg(debug_assertions)]
                    next.debug_validate(input);
                    let hash = key(&next);
                    (next, hash)
                },
            ));
            beam = next_beam;
        }

        best.unwrap()
    }
}
