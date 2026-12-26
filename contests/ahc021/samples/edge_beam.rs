// ./scripts/beam.sh で差分版を作るときに追加される。全経路の手数が同じ場合に使う。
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

fn search_edge(input: &problem::Input, state: State) -> State {
    use beam_config::{MAX_PER_HASH, WIDTH};
    if let Some(hash) = beam_config::ACTIVE_HASH {
        edge_beam::solve_edge_beam_by_key(input, state, WIDTH, MAX_PER_HASH, hash)
    } else {
        edge_beam::solve_edge_beam(input, state, WIDTH)
    }
}

impl edge_beam::Reversible for State {
    fn undo(&mut self, input: &Self::Input, action: &Self::Action) {
        State::undo(self, input, action);
    }
}

mod edge_beam {
    #[allow(unused_imports)]
    pub(crate) use crate::zobrist;
    // Euler tour の着想: thun-c/ahc_book_samples (Eita Aoki), eijirou
    // https://github.com/thun-c/ahc_book_samples/blob/main/03_koutiku/src/lib/edge_beam.hpp
    // 固定深さ。通常ビームと同じ「親の順位 → 手の列挙順」で同点を解く。
    use crate::framework::constructive::{select_beam, ConstructiveState, ScoredAction};

    pub trait Reversible: ConstructiveState + PartialEq {
        /// advance 直前の状態へ戻す。元の値が必要なら Action に含めておく。
        fn undo(&mut self, input: &Self::Input, action: &Self::Action);
    }

    enum Edge<A> {
        Enter(A),
        Leave(usize),   // 対応する Enter の添字
        Leaf(usize, A), // ビーム内の順位、最後の手
    }

    // 1つの親から出る候補を全て試す。release では State をコピーしない。
    fn expand<S: Reversible, K>(
        state: &mut S,
        input: &S::Input,
        moves: &mut Vec<(i64, S::Action, K)>,
        done: &mut Option<bool>,
        key: &impl Fn(&S) -> K,
    ) {
        #[cfg(debug_assertions)]
        let before = state.clone();
        for action in state.legal_actions(input) {
            state.advance(input, &action);
            #[cfg(debug_assertions)]
            state.debug_validate(input);
            let complete = state.is_complete(input);
            assert_eq!(
                *done.get_or_insert(complete),
                complete,
                "edge_beam requires a common terminal depth"
            );
            let value = state.evaluated_value(input);
            // undo すると親に戻るので、子のキーをここで確定する。
            let hash = key(state);
            state.undo(input, &action);
            #[cfg(debug_assertions)]
            assert!(*state == before, "undo must restore the entire state");
            moves.push((value, action, hash));
        }
    }

    // 生き残った葉にだけ子をつなぐ。空になった枝は閉じるときに落とす。
    fn rebuild<A>(
        tour: &mut Vec<Edge<A>>,
        next: &mut Vec<Edge<A>>,
        children: &mut [Vec<Edge<A>>],
        stack: &mut Vec<usize>,
    ) {
        use Edge::*;
        if tour.is_empty() {
            next.append(&mut children[0]);
        } else {
            for edge in tour.drain(..) {
                match edge {
                    Enter(a) => {
                        stack.push(next.len());
                        next.push(Enter(a));
                    }
                    Leave(_) => {
                        let start = stack.pop().unwrap();
                        if next.len() == start + 1 {
                            next.pop();
                        } else {
                            next.push(Leave(start));
                        }
                    }
                    Leaf(parent, a) if !children[parent].is_empty() => {
                        let start = next.len();
                        next.push(Enter(a));
                        next.append(&mut children[parent]);
                        next.push(Leave(start));
                    }
                    Leaf(..) => {}
                }
            }
        }
        std::mem::swap(tour, next);
    }

    pub fn solve_edge_beam<S: Reversible>(input: &S::Input, state: S, width: usize) -> S {
        solve_edge_beam_by_key(input, state, width, width, |_| ())
    }

    pub fn solve_edge_beam_by_key<S: Reversible, K: Eq + std::hash::Hash>(
        input: &S::Input,
        mut state: S,
        width: usize,
        max_per_key: usize,
        key: impl Fn(&S) -> K,
    ) -> S {
        use Edge::*;
        assert!(width > 0);
        if state.is_complete(input) {
            return state;
        }
        let mut tour = Vec::new();
        let mut next = Vec::new();
        let mut stack = Vec::new();
        let mut moves: Vec<Vec<_>> = (0..width).map(|_| Vec::new()).collect();
        let mut children: Vec<Vec<Edge<S::Action>>> = (0..width).map(|_| Vec::new()).collect();
        let mut candidates = Vec::new();
        let mut finished = false;
        loop {
            let mut done = None;
            if tour.is_empty() {
                expand(&mut state, input, &mut moves[0], &mut done, &key);
            }
            // どの葉にも共通な先頭の一本道は、以降の往復から外す。
            let mut prefix = 0;
            while prefix < tour.len()
                && matches!(tour.get(tour.len()-1-prefix), Some(Leave(i)) if *i == prefix)
            {
                let Enter(action) = &tour[prefix] else {
                    unreachable!()
                };
                state.advance(input, action);
                prefix += 1;
            }
            for edge in &tour[prefix..tour.len() - prefix] {
                match edge {
                    Enter(a) => state.advance(input, a),
                    Leave(i) => {
                        let Enter(a) = &tour[*i] else { unreachable!() };
                        state.undo(input, a);
                    }
                    Leaf(rank, a) => {
                        state.advance(input, a);
                        if finished && *rank == 0 {
                            return state;
                        }
                        if !finished {
                            expand(&mut state, input, &mut moves[*rank], &mut done, &key);
                        }
                        state.undo(input, a);
                    }
                }
            }
            for (parent, bucket) in moves.iter_mut().enumerate() {
                for (value, action, hash) in bucket.drain(..) {
                    candidates.push(ScoredAction {
                        parent,
                        action: (action, hash),
                        value,
                        order: candidates.len(),
                    });
                }
            }
            assert!(!candidates.is_empty(), "edge beam has no candidate");
            finished = done.unwrap();
            let selected = select_beam(
                &mut candidates,
                if finished { 1 } else { width },
                max_per_key,
                |c| ((c.parent, c.action.0), c.action.1),
            );
            for (rank, (parent, action)) in selected.enumerate() {
                children[parent].push(Leaf(rank, action));
            }
            tour.truncate(tour.len() - prefix);
            tour.drain(..prefix);
            rebuild(&mut tour, &mut next, &mut children, &mut stack);
        }
    }
}
