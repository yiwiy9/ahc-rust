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
