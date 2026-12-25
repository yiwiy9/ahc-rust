# lite で予行演習する

過去問の解法を見ずに、**自分の貪欲を1つ作り、評価を変えて比較し、そのままビームを試す**。本番も作成コマンド以外は同じ手順で進める。

## 1. 問題を選んで作成する

`ahc-rust` 直下で実行する。たとえば [AHC071](https://atcoder.jp/contests/ahc071/tasks/ahc071_a) なら次の3行。初回ビルド中に問題を読む。

```sh
./scripts/new.sh rehearsal071 --example=ahc071 --lite
cd contests/rehearsal071
./scripts/build.sh a
```

- [AHC073](https://atcoder.jp/contests/ahc073/tasks/ahc073_a) なら、上の `071` をすべて `073` に替える。どちらも同梱の公式ツールを使う。やり直すときは `rehearsal071b` など別名にする。
- **自力で解くときは `--lite` を付ける。** `--example=ahc071` だけで作ると、その問題の解答例が入る。
- 本番や別の過去問は問題公開後に `./scripts/new.sh ahcNNN --lite` を実行し、`cd contests/ahcNNN`。`NNN` は問題の番号に替える。公式ツールが取得できない場合は[当日の手順](contest-day.md#開始)へ。

## 2. 最初の合法解を書く

`src/bin/a.rs` に入っているのは **intro-heuristics A の例**。このままでは選んだ問題の入出力に合わない。元の例は `samples/lite.rs` に残っている。

まず「1回のループで何を決めるか」「何回で完成するか」を決める。1手が出力の複数行になってもよい。**全経路が同じ手数で終わる**なら、次の4か所を順に置き換える。

| 目印 | 書くもの |
| --- | --- |
| 変更1 | `Input` は変わらないデータ、`State` は次の判断に必要な情報、`Action` は今回の決定。タプルや配列でもよい。差分ビームを使わない間は `undo` を関数ごと消してよい。 |
| 変更2 | `main` で入力を読み、`let answer = greedy(&input, turns, initial);` にデータ・手数・初期状態を渡す。返ってくる `Vec<Action>` を出力形式に変換する。 |
| 変更3 | `choices` は `(評価の増分, 手)` のリストを返す。まずは最後まで進める合法な手を1個、`vec![(0, action)]` で返す。空だと貪欲は止まる。 |
| 変更4 | `apply` で選んだ手を `State` に反映する。手順の記録は `greedy` が行う。 |

冒頭のURLと `// AHC_LITE_V1`、`let answer = greedy(...);` の形を残す。`greedy` のループはそのままでよい。手数が定まらないときは、まず普通のループで合法解を作って採点する。

公式得点が小さいほどよい場合は、採点前に `ahc.toml` の `score_direction` を `"minimize"` にする。

```sh
./scripts/run-one.sh a 0
./scripts/save.sh a first 10
```

点数に加えて公式ツールのエラー表示も確認する。おかしいときは `./scripts/debug.sh a 0`、出力を目で確かめるなら `./scripts/vis.sh a 0`。

## 3. 貪欲を変えて比べる

`choices` に候補を増やし、何を優先するかを変えてみる。**評価は大きい方が勝ち、同点なら先頭**。ビームは全手の値を足すので、たとえば費用を減らすなら今回増えた費用にマイナスを付ける。先読みを入れるなら「今回の得点 ＋ 次の見込み − 今の見込み」を返す。

```sh
./scripts/save.sh a greedy 10
./scripts/compare.sh first greedy
```

`save` は同じ seed 0〜9 で採点し、ソースも保存する。完了してから次の案へ進む。名前を変えて繰り返す。以前の版に戻すときは `./scripts/list.sh` で番号を確認し、`./scripts/restore.sh 1` のように指定する。復元対象は `src` 全体。

## 4. 貪欲を残してビームを試す

`State` と `Action` が `Clone` できることを確認する。自作の構造体なら `#[derive(Clone)]` を付ける。**両方で使う工夫は `choices` と `apply` に書く。** `greedy` のループ内にだけ書いた処理はビームで実行されない。

```sh
./scripts/run-one.sh a 0
./scripts/beam.sh a 1 --out width1
./scripts/run-one.sh width1 0
cmp out/a/release/0000.txt out/width1/release/0000.txt
```

標準のループで候補・順序が毎回同じなら幅1と一致する。`cmp` が何も表示しなければ、幅を広げて点数と実行時間を比べる。

```sh
./scripts/beam.sh a 30
./scripts/save.sh beam beam30 10
./scripts/compare.sh greedy beam30
```

`src/bin/beam.rs` は作成時点のコピー。以降の `a.rs` の変更は同期されない。作り直す場合は `./scripts/beam.sh a 30 --out beam2` のように別名にする。幅だけ変えるなら `beam.rs` の `const WIDTH` を編集する。

## 5. 提出用ファイルとURLを確認する

予行演習はここまで。貪欲を選んだ場合は `beam` を `a` に替える。

```sh
./scripts/export.sh beam --file-only
grep -nF 'https://github.com/yiwiy9/ahc-rust/tree/main/templates' submit/beam.rs
```

URLを含むコメントが表示されれば記載を確認できた。`export` は識別コメントがあれば消えたURLを提出用コードに補う。識別コメントも消した場合は、自分で出典を確認して該当箇所に記す。

本番は `./scripts/export.sh beam` で同じ内容をファイルに保存し、クリップボードにもコピーする。提出画面に貼り付け、URLと提出する版を確認する。**自動で公開・提出する機能はない。** [短期AHCの公式ルール](https://info.atcoder.jp/entry/short-ahc-llm-rules-ja)に従い、AIを使って用意したコードは開始前に[公開先](https://github.com/yiwiy9/ahc-rust/tree/main/templates)で読めることも確認する。開催中は問題の考察・実装・デバッグなどに生成AIを使わない。

練習後に参照するなら [AHC071 の例](../examples/lite/ahc071.rs)・[AHC073 の例](../examples/lite/ahc073.rs)・[実験の過程と差分ビーム](lite.md)。
