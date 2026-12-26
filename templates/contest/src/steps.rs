type Input = Input;
type Action = Action;

// ここで終了できるか。true ならもう候補は聞かれない。
fn is_complete(&self, input: &Input) -> bool {
    self.output.schedule.len() == input.days
}

// 【変更3　候補】次に試す手を返す。未完なら最低1つ。最初は1候補でもよい。
// 貪欲は評価が最大の手を選ぶ。同点なら先頭を採るので順序もここで決める。
fn legal_actions(&self, _input: &Input) -> Vec<Action> {
    (0..TYPES).map(|contest| Action { contest }).collect()
}

// 【変更4　更新】選んだ1手を反映する。答えの記録もここで行う。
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
fn evaluated_value(&self, _input: &Input) -> i64 {
    self.value
}
