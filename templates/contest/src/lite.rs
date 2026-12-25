// AI-assisted template: https://github.com/yiwiy9/ahc-rust/tree/main/templates
// AHC_LITE_V1  冒頭の2行は残す。例は intro-heuristics A。
// 変更1〜4を今回の問題に合わせる。採点・保存・提出の手順はリポジトリ直下の docs/lite-rehearsal.md。
use proconio::input;

// 変更1  固定データ、次の判断に必要な状態、今回決める1手。手順は greedy が記録する。
type Input = (Vec<i64>, Vec<Vec<i64>>);
type State = [usize; 26]; // 最終開催日
type Action = (usize, usize); // 種類、更新前の開催日（undo 用）

// 変更2  入出力。ビームに移すなら greedy を呼ぶ let 文の形を残す。
// 引数は固定データ、手数、初期状態の順。answer には選んだ手が順に入る。
fn main() {
    input! { days: usize, c: [i64; 26], s: [[i64; 26]; days] }
    let input = (c, s);
    let answer = greedy(&input, days, [0; 26]);
    for (k, _) in answer {
        println!("{}", k + 1);
    }
}

// 変更3  i は 0 始まり。まずは vec![(0, action)] で合法な手を1つ返す。
// 候補を増やすときは (評価の増分, 手) を並べる。最大値を選び、同点なら先頭。
fn choices(input: &Input, i: usize, state: &State) -> Vec<(i64, Action)> {
    let (c, s) = input;
    let mut moves = vec![];
    for k in 0..26 {
        let mut gain = s[i][k];
        for j in 0..26 {
            if j != k {
                gain -= c[j] * (i + 1 - state[j]) as i64;
            }
        }
        moves.push((gain, (k, state[k])));
    }
    moves
}

// 変更4  選んだ手を状態に反映する。出力は main でまとめて行う。
fn apply(_: &Input, i: usize, state: &mut State, &(k, _): &Action) {
    state[k] = i + 1;
}

// 差分ビーム専用。貪欲・通常ビームで型を変えたら undo は関数ごと削除してよい。
#[allow(dead_code)]
fn undo(_: &Input, _: usize, state: &mut State, &(k, old): &Action) {
    state[k] = old;
}

// ビームにも使う工夫は choices と apply に書く。ビームではこのループを通らない。
#[allow(dead_code)]
fn greedy(input: &Input, turns: usize, mut state: State) -> Vec<Action> {
    let mut answer = Vec::new();
    for i in 0..turns {
        let (_, action) = choices(input, i, &state)
            .into_iter()
            .min_by_key(|a| std::cmp::Reverse(a.0))
            .expect("候補が空です");
        apply(input, i, &mut state, &action);
        answer.push(action);
    }
    answer
}
