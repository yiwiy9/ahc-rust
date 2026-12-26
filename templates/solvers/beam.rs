// AI-assisted template source:
// https://github.com/yiwiy9/ahc-rust/tree/main/templates
// intro-heuristicsで動く完成例。自分の貪欲からは ./scripts/beam.sh a 30 で作れる。
include!("../contest/src/advanced.rs");
include!("../snippets/beam.rs");

fn main() {
    let input = read_input();
    let state = search_beam(&input, State::new(&input));
    let output = state.into_output();
    #[cfg(debug_assertions)]
    checks::validate_output(&input, &output).expect("invalid output");
    print_answer(&output);
}
