# __CONTEST_ID__

**[初見の問題を State で解く手順](../../docs/contest-day.md)** に沿って、`src/bin/a.rs` だけを編集します。`./scripts/build.sh a` が済んだら手順2から始めます。ビルドや実行でコードを上書きしません。

解答例を指定して始めたときは [同梱サンプルの手順](../../docs/first-contest-guide.md)、`--lite` を選んだときは [lite の手順](../../docs/lite-rehearsal.md) を使います。

| 目印 | 決めること |
| --- | --- |
| 変更1 | `Input`、`Output` と読み書き |
| 変更2 | 1回の判断を `Action`、次に持ち越す情報を `State` にする。初期化、終了、答えの取り出しを決める |
| 変更3 | `legal_actions` で候補を出す |
| 変更4 | `advance` で採用した手を反映し、答えを記録する |
| 変更5 | `evaluated_value` で今の状態全体を評価する。大きいほど優先 |

公式得点が小さいほどよい場合だけ `ahc.toml` の `score_direction` を `"minimize"` にします。これはローカル採点結果を比較する向きです。

## 1ケース確認し、貪欲を保存する

```sh
./scripts/run-one.sh a 0
./scripts/save.sh a greedy 10
```

`0` は seed、`10` は件数です。`save` の成功表示を待って次へ進みます。調査には `./scripts/debug.sh a 0`、可視化を開き直すには `./scripts/vis.sh a 0` を使えます。

## ビームを試す

```sh
./scripts/beam.sh a 30
./scripts/run-one.sh beam 0
./scripts/save.sh beam beam30 10
./scripts/compare.sh greedy beam30
```

`a.rs` を残したまま `src/bin/beam.rs` ができます。新しい1枚の `mod beam_config` で幅や重複排除を調整できます。検算・差分ビーム・乱択・焼きなましは[サンプルの使い方](samples/README.md)を参照してください。

## 提出する

現在の貪欲なら `./scripts/export.sh a`、ビームなら `./scripts/export.sh beam` を実行します。以前の版を使うなら、先に `./scripts/list.sh` と `./scripts/restore.sh 保存ID` で `src` 全体を復元します。復元前のソースは自動退避します。

`submit/` への書き出しとクリップボードへのコピー後、Web の提出画面でコードと冒頭の URL を確認して送信します。
