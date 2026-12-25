// AI-assisted practice: AHC071 https://github.com/yiwiy9/ahc-rust/tree/main/examples/lite
// AHC_LITE_V1
// https://github.com/yiwiy9/ahc-rust/tree/main/templates
use proconio::input;

type Input = (Vec<i64>, Vec<u64>);
type State = u64; // 上段のレンガを支えるために必要な列
type Action = (u64, u64, Vec<(usize, usize)>); // 更新前後の支点、(左端, 幅)

fn main() {
    input! { _w: usize, h: usize, k: usize, c: [i64; 5], holes: [(usize, usize); k] }
    let mut rows = vec![0u64; h + 1];
    for (x, y) in holes {
        rows[h - 1 - y] |= 1 << x;
    }
    let input = (c, rows);
    let answer = greedy(&input, h, 0);
    println!("{}", answer.iter().map(|a| a.2.len()).sum::<usize>());
    for (i, (_, _, row)) in answer.into_iter().enumerate() {
        for (x, w) in row {
            println!("{x} {} {w}", h - 1 - i);
        }
    }
}

// 最上段から1段ずつ埋める。必要なマスを左からまとめ、幅の上限だけ変えて比較する。
fn choices(input: &Input, i: usize, state: &State) -> Vec<(i64, Action)> {
    let (cost, rows) = input;
    let mut moves = vec![];
    // 直前の段で仮に見積もった支点の数。この段では実費に置き換える。
    let previous = (state & !rows[i]).count_ones() as i64;
    for cap in [1, 3, 5, 7, 9] {
        let mut need = rows[i] | state;
        let mut row = vec![];
        let mut support = 0u64;
        let mut price = 0;
        while need != 0 {
            let x = need.trailing_zeros() as usize;
            let mut width = 1;
            for w in (3..=cap).step_by(2) {
                if x + w <= 60 && need >> (x + w - 2) & 3 != 0 {
                    width = w;
                }
            }
            row.push((x, width));
            price += cost[width / 2];
            support |= 1 << (x + width / 2);
            need &= !(((1 << width) - 1) << x);
        }
        // 下段の穴と位置が重なる支点なら、追加のレンガ負担は小さい。
        let extra = if i + 2 < rows.len() {
            (support & !rows[i + 1]).count_ones() as i64
        } else {
            0
        };
        moves.push((-price + 18 * (previous - extra), (*state, support, row)));
    }
    moves.dedup(); // 上限を変えても同じ並べ方なら、ビームの枠を1つだけ使う
    moves
}

fn apply(_: &Input, _: usize, s: &mut State, a: &Action) {
    *s = a.1;
}

#[allow(dead_code)]
fn undo(_: &Input, _: usize, s: &mut State, a: &Action) {
    *s = a.0;
}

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
