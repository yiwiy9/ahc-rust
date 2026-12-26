// AI-assisted practice: AHC073 https://github.com/yiwiy9/ahc-rust/tree/main/examples/state
// https://github.com/yiwiy9/ahc-rust/tree/main/templates
// AHC_SINGLE_FILE_TEMPLATE_V1
// 両方 false → 候補を追加 → 先読みを追加。貪欲でもビームでも同じ2か所を変える。
const DOUBLE_JUMP: bool = true;
const LOOKAHEAD: bool = true;

#[allow(unused_imports)]
use framework::constructive::solve_greedy;
use framework::constructive::ConstructiveState;
use problem::Input;
type P = (i32, i32);
const N: i32 = 128;
const START: [P; 3] = [(64, 64); 3];

fn main() {
    let (input, limit) = problem::read_input();
    let state = solve_greedy(&input, State::new(&input));
    problem::print_answer(&input, state.route, limit);
}

// 【変更1　入出力】区間ごとに選んだ手を最後に操作列へ展開する。
mod problem {
    use super::{Jump, P, START};
    use proconio::input;
    pub type Input = Vec<P>;

    pub fn read_input() -> (Input, usize) {
        input! { _n: i32, m: usize, _k: usize, t: usize, p: [(i32, i32); m+1] }
        (p, t)
    }

    pub fn print_answer(p: &Input, answer: Vec<Option<Jump>>, t: usize) {
        for (x, y) in START {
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
}
// 【変更2　1手と状態】次の目的地までを1手とする。徒歩だけなら jump は None。
#[derive(Clone)]
struct Action {
    jump: Option<Jump>,
    gain: i64,
}

#[derive(Clone, PartialEq)]
struct State {
    circles: [P; 3],
    route: Vec<Option<Jump>>,
    value: i64,
}

impl State {
    fn new(_: &Input) -> Self {
        Self {
            circles: START,
            route: vec![],
            value: 0,
        }
    }
}

impl ConstructiveState for State {
    type Input = Input;
    type Action = Action;

    fn is_complete(&self, p: &Input) -> bool {
        self.route.len() + 1 == p.len()
    }

    // 【変更3　候補】候補を増やす実験は candidates、先読みの実験はここで行う。
    fn legal_actions(&self, p: &Input) -> Vec<Action> {
        let i = self.route.len();
        let moves = candidates(p, i, &self.circles);
        let best = |ms: &[(i64, Option<Jump>)]| ms.iter().map(|m| m.0).max().unwrap();
        let now = best(&moves);
        moves
            .into_iter()
            .map(|(mut gain, jump)| {
                if LOOKAHEAD {
                    let mut next = self.circles;
                    if let Some(j) = jump {
                        next[j.id] = j.result().1;
                    }
                    let future = if i + 2 < p.len() {
                        best(&candidates(p, i + 1, &next))
                    } else {
                        0
                    };
                    // 前に見込んだ分を引き、先読みの二重計上を避ける。
                    gain += future - now;
                }
                Action { gain, jump }
            })
            .collect()
    }

    // 【変更4　更新】採用した区間だけ魔法陣の位置と履歴を更新する。
    fn advance(&mut self, _: &Input, action: &Action) {
        if let Some(j) = action.jump {
            self.circles[j.id] = j.result().1;
        }
        self.route.push(action.jump);
        self.value += action.gain;
    }

    // 【変更5　評価】現在までの値に、次の1区間の見込みも含める。
    fn evaluated_value(&self, _: &Input) -> i64 {
        self.value
    }

    fn evaluated_value_after(&self, _: &Input, action: &Action) -> i64 {
        self.value + action.gain
    }
}

impl State {
    #[allow(dead_code)]
    pub fn undo(&mut self, _: &Input, action: &Action) {
        if let Some(j) = action.jump {
            self.circles[j.id] = j.circle;
        }
        self.route.pop().unwrap();
        self.value -= action.gain;
    }
}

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
fn candidates(p: &Input, i: usize, state: &[P; 3]) -> Vec<(i64, Option<Jump>)> {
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

#[allow(dead_code)]
mod framework {
    pub mod constructive {
        include!("../../templates/contest/src/framework/constructive.rs");
    }
}
