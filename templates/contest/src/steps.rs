type Input = Input;
type Action = Action;

// ここで終了できるか。true ならもう候補は聞かれない。
fn is_complete(&self, input: &Input) -> bool {
    self.output.schedule.len() == input.days
}

// 【変更3　候補】次に試す手を返す。未完なら最低1つ。最初は1候補でもよい。
// ビームにも比較させたい手は、ここで1つに絞らずに全部返す。
fn legal_actions(&self, _input: &Input) -> Vec<Action> {
    // 実験例。true で同点時の優先順を逆にする。候補を作る部分だけ差し替えて使える。
    const REVERSE_TIES: bool = false;
    let mut actions = Vec::new();
    for contest in 0..TYPES {
        actions.push(Action { contest });
    }
    if REVERSE_TIES {
        actions.reverse();
    }
    actions
}

// 【変更4　更新】選んだ1手を反映する。答えの記録もここで行う。
// 候補の試行でも呼ばれる。記録先は self にして、実際の出力は print_answer に任せる。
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
// 貪欲もビームもこの値で比較する。重みを試すならここに定数を置く。
fn evaluated_value(&self, _input: &Input) -> i64 {
    self.value
}
