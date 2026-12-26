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
