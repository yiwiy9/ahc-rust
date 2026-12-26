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
pub fn solve_beam_fast<S: ConstructiveState>(input: &S::Input, initial: S, beam_width: usize) -> S {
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
