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
