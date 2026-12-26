// AI-assisted template source:
// https://github.com/yiwiy9/ahc-rust/tree/main/templates
// AHC_SINGLE_FILE_TEMPLATE_V1
// 冒頭の3行は残す。手順書は docs/contest-day.md。下は intro-heuristics A の例。
// この1枚を上から編集する。まず入出力 → 1手と状態 → 候補 → 更新 → 評価。
// 貪欲が動いたら ./scripts/beam.sh a 30 で別の1枚に複製できる。
// ビーム版の幅と重複排除を変えるときは mod beam_config を検索する。

fn main() {
    let input = read_input();
    let state = solve_greedy(&input, State::new(&input));
    let output = state.into_output();
    print_answer(&output);
}

include!("../base.rs");
