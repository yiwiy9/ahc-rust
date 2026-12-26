# テンプレートの生成元

提出コードの冒頭に記載する [公開先](https://github.com/yiwiy9/ahc-rust/tree/main/templates) です。`new` で生成元の `include!` を展開します。実装時は [初見の問題を State で解く手順](../docs/contest-day.md) と、生成した **`src/bin/a.rs` 1枚** を使います。ビルドや実行で再生成しません。

| 通常版の構成 | 生成元 |
| --- | --- |
| 入口 | [main](contest/src/bin/a.rs)・[初期コードの構成](contest/src/base.rs) |
| 変更1 | [入出力](contest/src/problem.rs) |
| 変更2 | [Action と State](contest/src/state.rs) |
| 変更3〜5 | [候補、更新、評価](contest/src/steps.rs) |
| 貪欲と共通処理 | [探索の実装](contest/src/framework/constructive.rs) |
| 軽量評価・検算・undo の完成例 | [greedy](solvers/greedy.rs)・[State の拡張](contest/src/constructive_state.rs)・[検算](contest/src/checks.rs) |
| 通常ビーム | [呼び出し](snippets/beam.rs)・[探索](framework/beam.rs) |
| 差分ビーム | [呼び出し](snippets/edge_beam.rs)・[探索](framework/edge_beam.rs) |
| 幅・重複排除 | [設定](snippets/beam_config.rs)・[Zobrist ハッシュ](framework/zobrist.rs) |

`./scripts/beam.sh a 30` は、作業中の `a.rs` を残して、`src/bin/beam.rs` 1枚を作ります。乱択・山登り・焼きなましには展開済みの `samples/` を使います。[過去問の実装例](../examples/state) と [実験手順](../docs/first-contest-guide.md) もあります。

## lite 版

[手順](../docs/lite-rehearsal.md)・[最初のループ](contest/src/lite_start.rs)・[分割した例](contest/src/lite.rs)・[探索への接続](snippets/lite_adapter.rs)・[通常ビーム](snippets/lite_beam.rs)・[差分ビーム](snippets/lite_edge.rs)・[過去問の実装例](../examples/lite)

## 保守時の検証

`python3 scripts/check-templates.py` で実際の生成・コンパイル・公式ツールによる採点・提出コードを確認できます。`python3 scripts/check-workflow.py` は保存・比較・復元と提出操作を確かめます。
