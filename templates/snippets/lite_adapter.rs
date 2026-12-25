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
        include!("../contest/src/framework/constructive.rs");
    }
}
