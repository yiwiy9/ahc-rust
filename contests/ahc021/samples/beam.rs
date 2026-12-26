// ./scripts/beam.sh がこの部分を追加して、solve_greedy を search_beam に替える。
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

#[allow(dead_code)]
fn search_beam(input: &problem::Input, state: State) -> State {
    use beam_config::{MAX_PER_HASH, WIDTH};
    if let Some(hash) = beam_config::ACTIVE_HASH {
        beam::solve_beam_by_key(input, state, WIDTH, MAX_PER_HASH, hash)
    } else {
        beam::solve_beam(input, state, WIDTH)
    }
}

mod beam {
    use crate::framework::constructive::{
        evaluate_action, select_beam, take_finished, ConstructiveState, ScoredAction,
    };
    #[allow(unused_imports)]
    pub(crate) use crate::zobrist;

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
