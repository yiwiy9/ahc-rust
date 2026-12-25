include!("lite_io.rs");

// 変更2　solve の中身を自分の解法に置き換える。普通の for や while でよい。
fn solve(input: &Input) -> Output {
    let mut last = [0usize; 26];
    let mut answer = Vec::new();
    for i in 0..input.days {
        // ① 候補を出して評価する。比較中は last を書き換えない。
        let mut moves = vec![];
        for k in 0..26 {
            let mut gain = input.satisfaction[i][k];
            for j in 0..26 {
                if j != k {
                    gain -= input.decay[j] * (i + 1 - last[j]) as i64;
                }
            }
            moves.push((gain, k));
        }

        // ② 1つ選ぶ。ここでは最大のものを選び、同点なら先頭を取る。
        let (_, k) = moves
            .into_iter()
            .min_by_key(|m| std::cmp::Reverse(m.0))
            .expect("候補が空です");

        // ③ 選んだ分だけ更新し、答えに記録する。
        last[k] = i + 1;
        answer.push(k);
    }
    answer
}

// ビームを試すときは samples/lite.rs で、①を choices、③の更新を apply に移した例を見る。
