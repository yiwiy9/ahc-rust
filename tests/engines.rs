//! Shared input must not require Clone; all engines use the same input reference.
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;

mod framework {
    pub mod constructive {
        include!("framework/constructive.rs");
    }
    pub mod beam {
        include!("framework/beam.rs");
    }
    pub mod edge_beam {
        include!("framework/edge_beam.rs");
    }
    pub mod beam_fast {
        include!("framework/beam_fast.rs");
    }
    pub mod zobrist {
        include!("framework/zobrist.rs");
    }
    pub mod random_search {
        include!("framework/random_search.rs");
    }
    pub mod local_search {
        include!("framework/local_search.rs");
        pub fn fixed_budget() -> SearchBudget {
            SearchBudget {
                started_at: std::time::Instant::now(),
                time_limit: std::time::Duration::from_secs(1),
                iteration_limit: Some(100),
            }
        }
    }
}

// Deliberately no Clone, Debug, or PartialEq: Input is not part of State.
struct Input {
    rewards: Vec<i64>,
    target: i64,
}

#[derive(Clone, Debug, PartialEq)]
struct Construction {
    actions: Vec<usize>,
    score: i64,
}

impl framework::constructive::ConstructiveState for Construction {
    type Input = Input;
    type Action = usize;
    fn is_complete(&self, input: &Input) -> bool {
        self.actions.len() == input.rewards.len()
    }
    fn legal_actions(&self, _: &Input) -> Vec<usize> {
        vec![0, 1]
    }
    fn advance(&mut self, input: &Input, action: &usize) {
        self.score += input.rewards[self.actions.len()] * *action as i64;
        self.actions.push(*action);
    }
    fn evaluated_value(&self, _: &Input) -> i64 {
        self.score
    }
    fn debug_validate(&self, input: &Input) {
        assert_eq!(
            self.score,
            self.actions
                .iter()
                .zip(&input.rewards)
                .map(|(&a, &b)| a as i64 * b)
                .sum()
        );
    }
}

impl framework::edge_beam::Reversible for Construction {
    fn undo(&mut self, input: &Input, action: &usize) {
        assert_eq!(self.actions.pop(), Some(*action));
        self.score -= input.rewards[self.actions.len()] * *action as i64;
    }
}

#[test]
fn construction_engines_share_non_clone_input() {
    let input = Input {
        rewards: vec![3, -4, 5],
        target: 3,
    };
    let initial = Construction {
        actions: vec![],
        score: 0,
    };
    let greedy = framework::constructive::solve_greedy(&input, initial.clone());
    assert_eq!(greedy.actions, vec![1, 0, 1]);
    assert_eq!(greedy.score, 8);
    assert_eq!(
        framework::beam::solve_beam(&input, initial.clone(), 4),
        greedy
    );
    assert_eq!(
        framework::beam_fast::solve_beam_fast(&input, initial.clone(), 4),
        greedy
    );
    assert_eq!(
        framework::edge_beam::solve_edge_beam(&input, initial.clone(), 4),
        greedy
    );
    let mut rng = Pcg64Mcg::seed_from_u64(42);
    assert_eq!(
        framework::random_search::solve_random_search(&input, &initial, 100, &mut rng),
        greedy
    );
}

#[derive(PartialEq)]
struct PreviewInput {
    clones: std::cell::Cell<usize>,
    depth: usize,
    branching: usize,
}

#[derive(PartialEq)]
struct PreviewState<'a> {
    input: &'a PreviewInput,
    path: Vec<usize>,
    score: i64,
    incorrect_preview: bool,
}

impl Clone for PreviewState<'_> {
    fn clone(&self) -> Self {
        self.input.clones.set(self.input.clones.get() + 1);
        Self {
            input: self.input,
            path: self.path.clone(),
            score: self.score,
            incorrect_preview: self.incorrect_preview,
        }
    }
}

impl framework::constructive::ConstructiveState for PreviewState<'_> {
    type Input = PreviewInput;
    type Action = usize;
    fn is_complete(&self, input: &PreviewInput) -> bool {
        self.path.len() == input.depth
    }
    fn legal_actions(&self, input: &PreviewInput) -> Vec<usize> {
        (0..input.branching).collect()
    }
    fn advance(&mut self, _: &PreviewInput, action: &usize) {
        self.score += *action as i64;
        self.path.push(*action);
    }
    fn evaluated_value(&self, _: &PreviewInput) -> i64 {
        self.score
    }
    fn evaluated_value_after(&self, _: &PreviewInput, action: &usize) -> i64 {
        // 不一致テストでは棄却される低評価の候補だけを意図的に壊す。
        self.score + *action as i64
            - if self.incorrect_preview && *action == 0 {
                1000
            } else {
                0
            }
    }
}

impl framework::edge_beam::Reversible for PreviewState<'_> {
    fn undo(&mut self, _: &PreviewInput, action: &usize) {
        self.path.pop();
        self.score -= *action as i64;
    }
}

fn preview_state(input: &PreviewInput, incorrect_preview: bool) -> PreviewState<'_> {
    PreviewState {
        input,
        path: Vec::new(),
        score: 0,
        incorrect_preview,
    }
}

#[test]
fn lightweight_evaluation_preserves_the_best_complete_path() {
    let input = PreviewInput {
        clones: std::cell::Cell::new(0),
        depth: 4,
        branching: 50,
    };
    let greedy = framework::constructive::solve_greedy(&input, preview_state(&input, false));
    let beam = framework::beam::solve_beam(&input, preview_state(&input, false), 3);
    let fast = framework::beam_fast::solve_beam_fast(&input, preview_state(&input, false), 3);
    for state in [greedy, beam, fast] {
        assert_eq!(state.path, vec![49; 4]);
        assert_eq!(state.score, 196);
    }
}

#[test]
#[cfg(not(debug_assertions))]
fn release_copies_only_retained_states_with_lightweight_evaluation() {
    let input = PreviewInput {
        clones: std::cell::Cell::new(0),
        depth: 4,
        branching: 50,
    };
    framework::constructive::solve_greedy(&input, preview_state(&input, false));
    assert_eq!(input.clones.get(), 0);
    framework::beam::solve_beam(&input, preview_state(&input, false), 3);
    assert_eq!(input.clones.replace(0), 4 * 3);
    framework::beam_fast::solve_beam_fast(&input, preview_state(&input, false), 3);
    // 最初の状態の保持に1回、その後は各層の採用3状態だけ。
    assert_eq!(input.clones.replace(0), 1 + 4 * 3);
    let result = framework::edge_beam::solve_edge_beam(&input, preview_state(&input, false), 3);
    assert_eq!(result.path, vec![49; 4]);
    assert_eq!(input.clones.get(), 0);
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "evaluated_value_after must match")]
fn debug_checks_lightweight_scores_even_for_discarded_actions() {
    let input = PreviewInput {
        clones: std::cell::Cell::new(0),
        depth: 1,
        branching: 2,
    };
    framework::beam::solve_beam(&input, preview_state(&input, true), 1);
}

#[test]
fn beam_ties_keep_the_same_generation_order_in_both_engines() {
    let input = Input {
        rewards: vec![0, 0, 0],
        target: 0,
    };
    let initial = Construction {
        actions: vec![],
        score: 0,
    };
    let beam = framework::beam::solve_beam(&input, initial.clone(), 3);
    let fast = framework::beam_fast::solve_beam_fast(&input, initial, 3);
    assert_eq!(beam.actions, vec![0, 0, 0]);
    assert_eq!(beam, fast);
}

#[derive(Debug, Clone, PartialEq)]
struct Local {
    parameter: i64,
    output: i64,
    score: i64,
}

#[derive(Debug, Clone, PartialEq)]
struct StaleOutput(Local);

impl framework::local_search::LocalSearchState for StaleOutput {
    type Input = Input;
    type Move = i64;
    fn evaluated_value(&self, _: &Input) -> i64 {
        self.0.score
    }
    fn propose_move<R: Rng + ?Sized>(&self, _: &Input, _: &mut R) -> Option<i64> {
        Some(1)
    }
    fn apply_move(&mut self, input: &Input, movement: &i64) {
        self.0.parameter += movement;
        // 意図的なバグ: スコアだけ更新し、解の再構築を忘れる。
        self.0.score = -(self.0.parameter * 2 - input.target * 2).abs();
    }
    fn undo_move(&mut self, input: &Input, movement: &i64) {
        self.0.parameter -= movement;
        self.0.rebuild(input);
    }
    fn debug_validate(&self, input: &Input) {
        self.0.debug_validate(input);
    }
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "assertion")]
fn debug_search_detects_score_updated_but_output_stale() {
    use framework::local_search::{fixed_budget, optimize, Acceptance};
    let input = Input {
        rewards: vec![],
        target: 3,
    };
    let state = StaleOutput(Local {
        parameter: 0,
        output: 0,
        score: -6,
    });
    let mut rng = Pcg64Mcg::seed_from_u64(42);
    optimize(
        &input,
        state,
        Acceptance::HillClimbing,
        fixed_budget(),
        &mut rng,
    );
}
impl Local {
    fn rebuild(&mut self, input: &Input) {
        self.output = self.parameter * 2;
        self.score = -(self.output - input.target * 2).abs();
    }
}
impl framework::local_search::LocalSearchState for Local {
    type Input = Input;
    type Move = i64;
    fn evaluated_value(&self, _: &Input) -> i64 {
        self.score
    }
    fn propose_move<R: Rng + ?Sized>(&self, _: &Input, rng: &mut R) -> Option<i64> {
        Some(if rng.random::<bool>() { 1 } else { -1 })
    }
    fn apply_move(&mut self, input: &Input, movement: &i64) {
        self.parameter += movement;
        self.rebuild(input);
    }
    fn undo_move(&mut self, input: &Input, movement: &i64) {
        self.parameter -= movement;
        self.rebuild(input);
    }
    fn debug_validate(&self, input: &Input) {
        let mut expected = self.clone();
        expected.rebuild(input);
        assert_eq!(*self, expected);
    }
}

#[test]
fn hill_and_annealing_rebuild_and_restore_output() {
    use framework::local_search::{fixed_budget, optimize, Acceptance, LocalSearchState};
    let input = Input {
        rewards: vec![],
        target: 3,
    };
    let mut initial = Local {
        parameter: 0,
        output: 0,
        score: 0,
    };
    initial.rebuild(&input);
    let before = initial.clone();
    initial.apply_move(&input, &2);
    assert_eq!(initial.output, 4);
    initial.undo_move(&input, &2);
    assert_eq!(initial, before);
    for acceptance in [
        Acceptance::HillClimbing,
        Acceptance::SimulatedAnnealing {
            start_temperature: 2.0,
            end_temperature: 0.01,
        },
    ] {
        let mut rng = Pcg64Mcg::seed_from_u64(42);
        let best = optimize(
            &input,
            initial.clone(),
            acceptance,
            fixed_budget(),
            &mut rng,
        );
        best.debug_validate(&input);
        assert_eq!(best.score, 0);
        assert_eq!(best.output, 6);
    }
}

// Branch factors, ties and parent ranking change across layers. The edge traversal
// visits leaves in tree order, which need not be the order of the reference beam.
#[derive(Debug, PartialEq, Clone)]
struct Walk {
    path: Vec<usize>,
    score: i64,
    bad_undo: bool,
}
impl framework::constructive::ConstructiveState for Walk {
    type Input = usize;
    type Action = (usize, i64);
    fn is_complete(&self, n: &usize) -> bool {
        self.path.len() == *n
    }
    fn legal_actions(&self, _: &usize) -> Vec<Self::Action> {
        let last = self.path.last().copied().unwrap_or(0);
        let branches = 1 + (last + self.path.len() * 3) % 5;
        (0..branches).map(|a| (a, self.score)).collect()
    }
    fn advance(&mut self, _: &usize, &(a, old): &Self::Action) {
        self.path.push(a);
        self.score = (old * 3 + a as i64 * 7 + self.path.len() as i64) % 11 - 4;
    }
    fn evaluated_value(&self, _: &usize) -> i64 {
        self.score
    }
}
impl framework::edge_beam::Reversible for Walk {
    fn undo(&mut self, _: &usize, &(_, old): &Self::Action) {
        if !self.bad_undo {
            self.path.pop();
        }
        self.score = old;
    }
}
#[test]
fn edge_matches_beam_across_pruning_ties_and_single_paths() {
    for n in [0, 1, 2, 3, 5, 13, 64, 140] {
        for width in [1, 2, 3, 6, 11, 32] {
            let initial = Walk {
                path: vec![],
                score: 0,
                bad_undo: false,
            };
            let expected = framework::beam::solve_beam(&n, initial.clone(), width);
            let got = framework::edge_beam::solve_edge_beam(&n, initial, width);
            assert_eq!(got, expected, "depth={n} width={width}");
        }
    }
}
#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "undo must restore")]
fn edge_debug_detects_stale_history_even_when_score_matches() {
    framework::edge_beam::solve_edge_beam(
        &1,
        Walk {
            path: vec![],
            score: 0,
            bad_undo: true,
        },
        1,
    );
}

#[test]
fn zobrist_supports_partial_keys_and_reversible_updates() {
    use framework::zobrist::{hash, key, replace};
    let mut values = [3, 3, 5, 7];
    assert_eq!(hash(&[]), 0);
    assert_eq!(hash(&values[..2]), key(0, 3) ^ key(1, 3));
    assert_ne!(key(0, 3), key(1, 3));
    let partial = hash(&values[..2]);
    let mut h = hash(&values);
    for (i, v) in [(3, 0), (2, 5), (3, 7), (2, usize::MAX)] {
        let old = values[i];
        let before = h;
        h = replace(h, i, old, v);
        values[i] = v;
        assert_eq!(h, hash(&values));
        assert_eq!(partial, hash(&values[..2]));
        assert_eq!(replace(h, i, v, old), before);
    }
}

#[test]
fn keys_limit_all_parents_together_before_cutting_to_width() {
    use framework::constructive::{select_beam, ScoredAction};
    // Later candidates may beat earlier ones with the same key. Keep generation order on ties.
    let select = |limit| {
        let mut candidates = [(0, 9), (0, 10), (0, 10), (1, 8), (2, 7), (3, 6)]
            .into_iter()
            .enumerate()
            .map(|(order, (action, value))| ScoredAction {
                parent: order / 2,
                action,
                value,
                order,
            })
            .collect();
        let result = select_beam(&mut candidates, 3, limit, |c| {
            assert!(c.order < 5, "stop once the beam is full");
            (c.order, c.action)
        })
        .collect::<Vec<_>>();
        assert!(candidates.is_empty());
        result
    };
    assert_eq!(select(1), [1, 3, 4]);
    assert_eq!(select(2), [1, 2, 3]);
    assert_eq!(select(3), [1, 2, 0]);
}

#[test]
#[should_panic(expected = "MAX_PER_HASH")]
fn zero_per_key_is_invalid() {
    let mut candidates = Vec::<framework::constructive::ScoredAction<()>>::new();
    let _ = framework::constructive::select_beam(&mut candidates, 3, 0, |_| ((), ())).count();
}

// A small independent reference advances every child, then stably ranks and filters each layer.
fn reference_by_key(n: usize, initial: Walk, width: usize, limit: usize) -> Walk {
    use framework::constructive::ConstructiveState;
    let mut layer = vec![initial];
    for _ in 0..n {
        let mut next = Vec::new();
        for state in layer {
            for action in state.legal_actions(&n) {
                let mut child = state.clone();
                child.advance(&n, &action);
                next.push(child);
            }
        }
        next.sort_by_key(|s| std::cmp::Reverse(s.score));
        let mut counts = [0; 3];
        next.retain(|s| {
            let count = &mut counts[s.path.last().unwrap() % 3];
            *count += 1;
            *count <= limit
        });
        next.truncate(width);
        layer = next;
    }
    layer.remove(0)
}

#[test]
fn keyed_engines_match_reference_with_ties_repeated_keys_and_pruning() {
    let initial = Walk {
        path: vec![],
        score: 0,
        bad_undo: false,
    };
    let key = |s: &Walk| framework::zobrist::key(0, s.path.last().unwrap() % 3);
    let mut changed = false;
    for n in [0, 1, 2, 4, 13, 64] {
        for width in [1, 2, 3, 5, 17] {
            for cap in [1, 2, 3] {
                let expected = reference_by_key(n, initial.clone(), width, cap);
                let beam = framework::beam::solve_beam_by_key(&n, initial.clone(), width, cap, key);
                let edge = framework::edge_beam::solve_edge_beam_by_key(
                    &n,
                    initial.clone(),
                    width,
                    cap,
                    key,
                );
                let fast = framework::beam_fast::solve_beam_fast_by_key(
                    &n,
                    initial.clone(),
                    width,
                    cap,
                    key,
                );
                assert_eq!(beam, expected, "depth={n} width={width} cap={cap}");
                assert_eq!(edge, expected, "depth={n} width={width} cap={cap}");
                assert_eq!(fast, expected, "depth={n} width={width} cap={cap}");
                changed |= expected != framework::beam::solve_beam(&n, initial.clone(), width);
            }
        }
    }
    assert!(changed, "the fixture must actually exercise pruning");
}

// The shorter branch must never be expanded again. The longer one can still win.
#[derive(Clone, PartialEq, Debug)]
struct Uneven(Vec<u8>);

impl framework::constructive::ConstructiveState for Uneven {
    type Input = (i64, i64);
    type Action = u8;

    fn is_complete(&self, _: &Self::Input) -> bool {
        self.0 == [0] || self.0.len() == 2
    }
    fn legal_actions(&self, input: &Self::Input) -> Vec<u8> {
        assert!(!self.is_complete(input));
        if self.0.is_empty() {
            vec![0, 1]
        } else {
            vec![2]
        }
    }
    fn advance(&mut self, input: &Self::Input, action: &u8) {
        assert!(!self.is_complete(input));
        self.0.push(*action);
    }
    fn evaluated_value(&self, &(early, late): &Self::Input) -> i64 {
        match self.0.as_slice() {
            [0] => early,
            [1, 2] => late,
            _ => 10,
        }
    }
}

#[test]
fn completed_paths_keep_their_scores_and_need_no_padding() {
    use framework::{beam::solve_beam_by_key, beam_fast::solve_beam_fast_by_key};
    for (input, width, path) in [
        ((11, 12), 2, vec![1, 2]), // first in the beam finishes early
        ((9, 8), 2, vec![0]),      // a later entry finishes early and wins
        ((9, 9), 2, vec![0]),      // tie goes to the earlier completion
        ((11, 12), 1, vec![0]),    // width one still follows greedy
        ((9, 8), 1, vec![1, 2]),   // discarded paths cannot come back
    ] {
        for start in [Uneven(vec![]), Uneven(vec![0])] {
            let expected = if start.0.is_empty() {
                Uneven(path.clone())
            } else {
                start.clone()
            };
            let key = |s: &Uneven| s.0[0];
            assert_eq!(
                solve_beam_by_key(&input, start.clone(), width, 1, key),
                expected
            );
            assert_eq!(
                solve_beam_fast_by_key(&input, start, width, 1, key),
                expected
            );
        }
    }
}
