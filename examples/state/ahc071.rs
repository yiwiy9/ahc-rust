// AI-assisted practice: AHC071 https://github.com/yiwiy9/ahc-rust/tree/main/examples/state
// https://github.com/yiwiy9/ahc-rust/tree/main/templates
// AHC_SINGLE_FILE_TEMPLATE_V1
// 1段ずつ決める例。見積もりの重みを 0 → 18 と変えて比べる。
const WEIGHT: i64 = 18;

#[allow(unused_imports)]
use framework::constructive::solve_greedy;
use framework::constructive::ConstructiveState;
use problem::Input;

fn main() {
    let input = problem::read_input();
    let state = solve_greedy(&input, State::new(&input));
    problem::print_answer(state.rows);
}

// 【変更1　入出力】上から順に行を扱い、答えを印字するときに y を戻す。
mod problem {
    use proconio::input;

    pub struct Input {
        pub cost: Vec<i64>,
        pub holes: Vec<u64>,
    }

    pub fn read_input() -> Input {
        input! { _w: usize, h: usize, k: usize, cost: [i64; 5], cells: [(usize, usize); k] }
        let mut holes = vec![0; h];
        for (x, y) in cells {
            holes[h - 1 - y] |= 1 << x;
        }
        Input { cost, holes }
    }

    pub fn print_answer(rows: Vec<super::Action>) {
        let h = rows.len();
        println!("{}", rows.iter().map(|a| a.bricks.len()).sum::<usize>());
        for (i, row) in rows.into_iter().enumerate() {
            for (x, w) in row.bricks {
                println!("{x} {} {w}", h - 1 - i);
            }
        }
    }
}

// 【変更2　1手と状態】1段の置き方を選ぶ。次の段に必要な列をビット列で持つ。
#[derive(Clone, PartialEq)]
struct Action {
    bricks: Vec<(usize, usize)>,
    support: u64,
    gain: i64,
}

#[derive(Clone, PartialEq)]
struct State {
    rows: Vec<Action>,
    value: i64,
}

impl State {
    fn new(_: &Input) -> Self {
        Self {
            rows: vec![],
            value: 0,
        }
    }

    fn support(&self) -> u64 {
        self.rows.last().map_or(0, |a| a.support)
    }
}

impl ConstructiveState for State {
    type Input = Input;
    type Action = Action;

    fn is_complete(&self, input: &Input) -> bool {
        self.rows.len() == input.holes.len()
    }

    // 【変更3　候補】レンガ幅の上限を変え、左からまとめる。
    fn legal_actions(&self, input: &Input) -> Vec<Action> {
        let i = self.rows.len();
        let above = self.support();
        let previous = (above & !input.holes[i]).count_ones() as i64;
        let mut moves = vec![];
        for cap in [1, 3, 5, 7, 9] {
            let mut need = input.holes[i] | above;
            let mut bricks = vec![];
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
                bricks.push((x, width));
                price += input.cost[width / 2];
                support |= 1 << (x + width / 2);
                need &= !(((1 << width) - 1) << x);
            }
            // 前の段で見積もった分を戻し、この段の実費と次の段の見積もりを引く。
            let extra = input
                .holes
                .get(i + 1)
                .map_or(0, |&holes| (support & !holes).count_ones() as i64);
            moves.push(Action {
                bricks,
                support,
                gain: -price + WEIGHT * (previous - extra),
            });
        }
        moves.dedup();
        moves
    }

    // 【変更4　更新】選んだ行をそのまま出力履歴に残す。
    fn advance(&mut self, _: &Input, action: &Action) {
        self.value += action.gain;
        self.rows.push(action.clone());
    }

    // 【変更5　評価】各手の増分を合計したものが状態の値。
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
        self.rows.pop().unwrap();
        self.value -= action.gain;
    }
}

#[allow(dead_code)]
mod framework {
    pub mod constructive {
        include!("../../templates/contest/src/framework/constructive.rs");
    }
}
