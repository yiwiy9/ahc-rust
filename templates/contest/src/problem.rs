use proconio::input;

// 【変更1　入出力】問題文から Input と答え全体の Output を決め、読み書きを合わせる。
// 例では毎日の開催種別を選ぶ。ここではまだ1手の単位を決めなくてよい。
pub const TYPES: usize = 26;

// 入力はmainで一つだけ持ち、探索へ&Inputで渡す。Stateにコピーしない。
#[derive(Debug)]
pub struct Input {
    pub days: usize,
    pub decay: Vec<i64>,
    pub satisfaction: Vec<Vec<i64>>,
}

// 文字列化はprint_answerだけで行う。内部では問題に合う型で解を持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    pub schedule: Vec<usize>, // 各日に開催する種類。内部では0-indexed。
}

pub fn read_input() -> Input {
    input! {
        days: usize,
        decay: [i64; TYPES],
        satisfaction: [[i64; TYPES]; days],
    }
    Input {
        days,
        decay,
        satisfaction,
    }
}

pub fn print_answer(output: &Output) {
    for &contest in &output.schedule {
        println!("{}", contest + 1); // 提出形式は1-indexed。
    }
}
