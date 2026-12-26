// AI-assisted template: https://github.com/yiwiy9/ahc-rust/tree/main/templates
// AHC_LITE_V1  冒頭の2行は残す。手順は docs/lite-rehearsal.md。
use proconio::input;

// 変更1　問題文を見て、入力と出力を決める。下は intro-heuristics A の例。
struct Input {
    days: usize,
    decay: Vec<i64>,
    satisfaction: Vec<Vec<i64>>,
}
type Output = Vec<usize>; // 答え全体。例では各日の種類を 0 始まりで持つ。

fn main() {
    input! { days: usize, decay: [i64; 26], satisfaction: [[i64; 26]; days] }
    let input = Input {
        days,
        decay,
        satisfaction,
    };
    let output = solve(&input);
    for k in output {
        println!("{}", k + 1);
    }
}

// 変更2　同じ貪欲をビームでも使えるように分けた例。ここまでの入出力は共通。
fn solve(input: &Input) -> Output {
    let answer = greedy(input, input.days, [0; 26]);
    answer.into_iter().map(|(k, _)| k).collect()
}

type Action = (usize, usize); // 選んだ種類 k と、差分ビームの undo にだけ使う旧値
type State = [usize; 26]; // 次の判断に持ち越す last

// ① 候補を出して評価する。i は 0 始まり。候補は (評価の増分, 手) のリスト。
fn choices(input: &Input, i: usize, last: &State) -> Vec<(i64, Action)> {
    let mut moves = vec![];
    for k in 0..26 {
        let mut gain = input.satisfaction[i][k];
        for j in 0..26 {
            if j != k {
                gain -= input.decay[j] * (i + 1 - last[j]) as i64;
            }
        }
        moves.push((gain, (k, last[k])));
    }
    moves
}

// ③ 選んだ分だけ更新する。手の記録は探索側が行う。
fn apply(_: &Input, i: usize, last: &mut State, &(k, _): &Action) {
    last[k] = i + 1;
}

// 差分ビームを使わないなら、旧値とこの関数は不要。
#[allow(dead_code)]
fn undo(_: &Input, _: usize, last: &mut State, &(k, old): &Action) {
    last[k] = old;
}

// ② 1つ選ぶ。最大値を選び、同点なら先頭。この関数はそのままコピーできる。
// beam.sh は solve の呼び出し先を差し替える。choices と apply は共通。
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
