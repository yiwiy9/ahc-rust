# State の過去問サンプルと実験手順

**本番や未挑戦の過去問は [初見の問題を State で解く手順](contest-day.md) から始める。** ここでは、同梱の公式ツールで動かせる解答例を扱う。`--example` を指定するのはこの練習だけ。

## まず1枚のコードを読む

`ahc-rust` 直下で、見たい例を1つ選ぶ。既存の作業フォルダがある場合は練習用の名前を変える。Cargo の依存がキャッシュ済みならオフラインで動く。

| 作成コマンド | 1手 | 実験する箇所 |
| --- | --- | --- |
| `./scripts/new.sh intro-practice --example` | 次の日の開催種別を選ぶ | `advance` で満足度を更新する最初の例 |
| `./scripts/new.sh practice071 --example=ahc071` | [AHC071](../examples/state/ahc071.rs) の1段の置き方を決める | `WEIGHT` で次の段の見積もりを変える |
| `./scripts/new.sh practice073 --example=ahc073` | [AHC073](../examples/state/ahc073.rs) の次の目的地までの区間を決める | `DOUBLE_JUMP` で候補、`LOOKAHEAD` で先読みを変える |

作成した `contests/練習名` に移動して `src/bin/a.rs` を開く。生成されたファイルには探索もすべて入っている。`./scripts/run-one.sh a 0` で1ケース動かし、`./scripts/debug.sh a 0` で検算する。

### intro で確認すること

初期版と `samples/complete/greedy.rs` は同じ手を選ぶ。初期版は各候補を複製して進める。完成例は `evaluated_value_after` で同じ値を直接計算し、`debug_validate` で全体の再計算と照合する。`undo` は直前の1手を取り消す。

```sh
cd contests/intro-practice
cp -n samples/complete/greedy.rs src/bin/full.rs
./scripts/save.sh a simple 10
./scripts/debug.sh full 0
./scripts/save.sh full preview 10
./scripts/compare.sh simple preview
```

`simple` と `preview` は点数が同じになる。評価の比較方法だけを変えたときの確認に使える。

### AHC071 で評価を試す

`contests/practice071` に移動する。`a.rs` の `WEIGHT` をまず `0` にして `./scripts/save.sh a cost 10`、次に `18` へ戻して `./scripts/save.sh a estimate 10` を実行する。`./scripts/compare.sh cost estimate` で同じ入力の差を見る。

`legal_actions` が候補ごとの増分を `Action.gain` に入れる。`advance` が増分を蓄積し、`evaluated_value` は累積値を返す。`evaluated_value_after` は `self.value + action.gain` を返す。異なる親からの候補を比べるビームでも、ここで同じ値を使える。

### AHC073 で候補と先読みを順に試す

`contests/practice073` に移動する。`a.rs` 冒頭の定数を変えるたびにファイルを保存し、表の順で実行する。

| `DOUBLE_JUMP` | `LOOKAHEAD` | 実験内容 | コマンド |
| --- | --- | --- | --- |
| `false` | `false` | 徒歩と1回の転移を比較 | `./scripts/save.sh a single 10` |
| `true` | `false` | 候補を追加 | `./scripts/save.sh a double 10` |
| `true` | `true` | 次の区間の見込みを追加 | `./scripts/save.sh a greedy 10` |

```sh
./scripts/compare.sh single double
./scripts/compare.sh double greedy
./scripts/beam.sh a 30
./scripts/save.sh beam beam30 10
./scripts/compare.sh greedy beam30
```

`legal_actions` で区間ごとの候補を比較し、`advance` ではその決定だけを保存する。実際の出力への変換は `print_answer` にまとめてある。1手が複数の出力行に対応する例として読める。

### 同じ貪欲から差分ビームも試す

AHC071・073 の両方に `undo` を実装してある。全経路の手数が同じなので、通常ビームと同じ幅で比較できる。以下は `beam30` を保存した後の例。

```sh
./scripts/beam.sh a 30 --edge
./scripts/debug.sh edge 0
./scripts/save.sh edge edge30 10
./scripts/compare.sh beam30 edge30
```

同じ入力、幅、設定で両者の出力が一致することを確認する。時間の比較には release の計測を使う。重複排除は[通常版の手順](contest-day.md#任意で重複を減らす)に沿って追加できる。

以前の [lite 版のコードと実測値](lite.md) も残している。`choices` が返す各手の増分と、State 版の `evaluated_value` が返す状態全体の値の違いに注意する。
