// AI-assisted template source:
// https://github.com/yiwiy9/ahc-rust/tree/main/templates
// AHC_SINGLE_FILE_TEMPLATE_V1
// intro の完成例。変更1〜5に軽量評価、検算、差分ビーム用の undo を追加した。

fn main() {
    let input = read_input();
    let state = solve_greedy(&input, State::new(&input));
    let output = state.into_output();
    print_answer(&output);
}

include!("../contest/src/advanced.rs");
