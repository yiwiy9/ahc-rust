include!("state.rs");

impl ConstructiveState for State {
    include!("steps.rs");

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
