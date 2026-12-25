// AI-assisted practice: AHC073 https://github.com/yiwiy9/ahc-rust/tree/main/examples/lite
// AHC_LITE_V1
// https://github.com/yiwiy9/ahc-rust/tree/main/templates
use proconio::input;

// 両方 false → 2連続転移を追加 → 1区間先まで評価。探索ループは共通。
const DOUBLE_JUMP: bool = true;
const LOOKAHEAD: bool = true;

type P = (i32, i32);
const N: i32 = 128;
type Input = Vec<P>;
type State = [P; 3];
type Action = Option<Jump>; // None は徒歩のみ

#[derive(Clone, Copy, PartialEq)]
struct Jump {
    id: usize,
    circle: P,
    from: P,
    twice: bool,
}

fn dist(a: P, b: P) -> i32 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

fn reflect(s: P, c: P) -> P {
    (2 * c.0 - s.0, 2 * c.1 - s.1)
}

impl Jump {
    // (転移後の自分、移動した魔法陣)。1回目の出発点が2回目の魔法陣になる。
    fn result(self) -> (P, P) {
        let first = reflect(self.from, self.circle);
        if self.twice {
            (reflect(first, self.from), first)
        } else {
            (first, self.from)
        }
    }
}

// 1手は次の目的地まで。魔法陣が端に寄るほど減点し、最後は実際の歩数だけで比べる。
fn candidates(p: &Input, i: usize, state: &State) -> Vec<(i64, Action)> {
    let (s, g) = (p[i], p[i + 1]);
    let penalty = |(x, y): P| (x - 64).pow(2) + (y - 64).pow(2);
    let last = i + 2 == p.len();
    let refund = if last {
        state.iter().copied().map(penalty).sum()
    } else {
        0
    };
    let mut moves = Vec::with_capacity(1 + 2 * state.len());
    moves.push((i64::from(refund), None));
    for (id, &c) in state.iter().enumerate() {
        if state[..id].contains(&c) {
            continue; // 重なった魔法陣はどれを使っても同じ
        }
        let mut add = |from, twice| {
            let jump = Jump {
                id,
                circle: c,
                from,
                twice,
            };
            let (to, next) = jump.result();
            let inside = |(x, y): P| (0..N).contains(&x) && (0..N).contains(&y);
            if !inside(next) || !inside(to) {
                return;
            }
            let saved = dist(s, g) - dist(s, from) - 1 - i32::from(twice) - dist(to, g);
            // 今は遠回りでも、魔法陣が中央に戻る手を残す。
            let delta = if last {
                refund
            } else {
                penalty(c) - penalty(next)
            };
            moves.push((i64::from(40 * saved + delta), Some(jump)));
        };
        // 1回転移。転移先が盤内で歩数が最小になる出発点のうち中央に近い方。
        let depart = |s: i32, c: i32, g: i32| {
            let a = 2 * c - (2 * c - s).clamp(0, N - 1);
            let b = (2 * c - g).clamp(0, N - 1);
            64.clamp(a.min(b), a.max(b))
        };
        add((depart(s.0, c.0, g.0), depart(s.1, c.1, g.1)), false);
        if DOUBLE_JUMP {
            // 2回転移すると 3 * from - 2 * c に着く。目的地から逆算して四捨五入。
            add(((g.0 + 2 * c.0 + 1) / 3, (g.1 + 2 * c.1 + 1) / 3), true);
        }
    }
    moves
}

fn choices(p: &Input, i: usize, state: &State) -> Vec<(i64, Action)> {
    let mut moves = candidates(p, i, state);
    if LOOKAHEAD {
        // 前の区間で見込んだ値を引いて、ビームでの二重計上を防ぐ。
        let best = |ms: &[(i64, Action)]| ms.iter().map(|m| m.0).max().unwrap();
        let now = best(&moves);
        for (gain, action) in &mut moves {
            let mut next = *state;
            apply(p, i, &mut next, action);
            let future = if i + 2 < p.len() {
                best(&candidates(p, i + 1, &next))
            } else {
                0
            };
            *gain += future - now;
        }
    }
    moves
}

fn apply(_: &Input, _: usize, state: &mut State, action: &Action) {
    if let Some(jump) = action {
        state[jump.id] = jump.result().1;
    }
}

#[allow(dead_code)]
fn undo(_: &Input, _: usize, state: &mut State, action: &Action) {
    if let Some(jump) = action {
        state[jump.id] = jump.circle;
    }
}

fn main() {
    input! { _n: i32, m: usize, _k: usize, t: usize, p: [(i32, i32); m+1] }
    let circles = [(64, 64); 3];
    let answer = greedy(&p, m, circles);
    for (x, y) in circles {
        println!("{x} {y}");
    }
    let mut out = String::new();
    for (i, action) in answer.into_iter().enumerate() {
        let mut s = p[i];
        if let Some(jump) = action {
            walk(&mut out, s, jump.from);
            out += &format!("J {} {}\n", jump.circle.0, jump.circle.1);
            if jump.twice {
                out += &format!("J {} {}\n", jump.from.0, jump.from.1);
            }
            s = jump.result().0;
        }
        walk(&mut out, s, p[i + 1]);
    }
    debug_assert!(out.lines().count() <= t);
    print!("{out}");
}

fn walk(out: &mut String, (i, j): P, (r, c): P) {
    for _ in i..r {
        *out += "D\n";
    }
    for _ in r..i {
        *out += "U\n";
    }
    for _ in j..c {
        *out += "R\n";
    }
    for _ in c..j {
        *out += "L\n";
    }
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
