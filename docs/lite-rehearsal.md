# 初見の問題を lite で解く手順

本番も未挑戦の過去問も同じ手順で進める。**初回提出は手順1〜3から[手順6](#6-提出する)へ。** その後、手順4で貪欲を改良し、必要なら手順5でビームを試す。

初めてこの環境を使うときは `ahc-rust` 直下で `./scripts/doctor.sh` を実行する。最後に `Ready.` と出れば必須コマンドは揃っている。この手順では `pahcer` は不要。

## 1. 問題が公開されたら作業フォルダを作る

VS Code で `ahc-rust` を開き、直下で次の3行を実行する。**2か所の `ahcNNN` を、問題ページの URL で `/contests/` の直後にある ID に置き換える。** 先頭のゼロも残す。

```sh
./scripts/new.sh ahcNNN --lite
cd contests/ahcNNN
./scripts/build.sh a
```

`--lite` は短い貪欲のひな形を選ぶ指定。`new` は初回だけ実行し、公式ツールを取得する。表示される `Next` の `doctor.sh` は環境確認用。**以降のコマンドはすべて `contests/ahcNNN` の中で実行する。**

初回ビルド中に問題文を読み、入出力の形式、不正解になる条件、得点の計算方法、実行時間制限を確認する。公式得点が小さいほどよいときだけ、`ahc.toml` の `score_direction` を `"minimize"` に変える。

**準備完了の目印**は `src/bin/a.rs` と `tools/in/0000.txt` が揃うこと。初回ビルドで確認できるのはひな形のコンパイルと入力生成まで。採点は手順2の後に行う。公式ツールの取得に失敗したら[手動での取得手順](contest-day.md#公式ツールを取得できないとき)へ。

## 2. `src/bin/a.rs` を今回の問題に合わせる

生成直後のコードは入出力も含めて intro-heuristics A の例。元の例は `samples/lite.rs` に残る。**冒頭の URL と `// AHC_LITE_V1` は残し、`a.rs` の「変更1〜4」を書き換える。**

まず「ループ1回で何を決めるか」「何回で完成するか」を考える。1回の判断で複数行を出力してもよい。手数が決まれば `greedy` のループはそのまま使える。`i` は 0 から始まる手番。

| 目印 | 最初に書くこと |
| --- | --- |
| 変更1　型 | `Input` に固定データ、`State` に次の判断に必要な情報、`Action` に今回の決定を入れる。タプルや配列でもよい。差分ビーム用の `undo` は関数ごと削除してよい。 |
| 変更2　`main` | 入力を読み、`let answer = greedy(&input, turns, initial);` に入力、手数、初期状態を渡す。返ってきた `Vec<Action>` を問題の形式で出力する。 |
| 変更3　`choices` | `(評価の増分, 手)` の候補を返す。最初は合法な手を1つ選んで `vec![(0, action)]` でよい。途中で候補が空になると貪欲は止まる。 |
| 変更4　`apply` | 選んだ手を `State` に反映する。手順は `greedy` が記録する。 |

手数を決められない段階では、`main` に普通のループを書いて先に出力を作ってもよい。使わない例のコードは外す。後から1手の単位が決まったら、`samples/lite.rs` を見ながら候補選びと状態更新を `choices` と `apply` に切り出せる。

## 3. 1ケース確認して、最初の解を保存する

ファイルを保存して実行する。`a` は `src/bin/a.rs`、`0` は入力の番号（seed）。実行時に自動でビルドされる。

```sh
./scripts/run-one.sh a 0
```

1. `score=` と `time=` のほかに、`[vis seed=0000]` などの診断を読む。**不正な出力でも点数が出ることがある。** 0点のときも診断の内容で判断する。
2. `out/a/release/0000.txt` が出力形式に合っているか確認する。`visualization=` が出たら `./scripts/vis.sh a 0` で動きを見る。
3. 問題があれば同じ seed で修正を確認する。実行時エラーなら `./scripts/debug.sh a 0` を使う。調査用の表示は `eprintln!` にして解の出力と分ける。

問題がなければ、seed 0〜9 で採点してソースと結果を `first` という名前で保存する。

```sh
./scripts/save.sh a first 10
```

`save` 中にソースを書き換えると保存に失敗する。`Saved snapshot` が出たら保存完了。各ケースでエラーがなく、実行時間に余裕があれば、[手順6](#6-提出する) の `./scripts/export.sh a` で初回提出に進む。

## 4. 貪欲を変えて比べる

`choices` に候補を増やすか、評価を1つ変える。評価は大きい方が勝ち、同点なら先頭を選ぶ。ビームでは各手の値を足すので、今回の増分を返す。費用を減らすなら今回増えた費用の符号を反転する。

```sh
./scripts/save.sh a greedy 10
./scripts/compare.sh first greedy
```

`compare` に渡すのは保存名。`improvement` が正なら、同じ10ケースの平均で後の案が改善した。たとえば seed 7 だけ遅いときは `./scripts/run-one.sh a 7` で見直す。次の実験は `greedy2` などの別名で保存し、同じ件数で比べる。

採用する貪欲を `a.rs` に戻したいときは[手順6の復元方法](#6-提出する)を使う。ビームに進まず、ここで提出してもよい。

## 5. 必要なら貪欲を残してビームを試す

すべての経路が同じ手数で完成するときに使う。移行前に次の3点を確認する。

- `main` に `let answer = greedy(...);` の形の呼び出しが1つある。
- `State` と `Action` を複製できる。自作の構造体なら `#[derive(Clone)]` を付ける。
- 候補の選び方や評価は `choices` に、状態の更新は `apply` に書いてある。`greedy` のループ内だけに書いた処理はビームに引き継がれない。

```sh
./scripts/beam.sh a 30
./scripts/run-one.sh beam 0
./scripts/save.sh beam beam30 10
./scripts/compare.sh greedy beam30
```

`30` はビーム幅の例。`compare` の `greedy` には、元にした貪欲の保存名を指定する。生成された `src/bin/beam.rs` は作成時点のコピーで、`a.rs` と別々に編集できる。幅を変えるときは `beam.rs` の `const WIDTH` を編集する。

得点が伸びても実行時間が制限に近ければ、幅を小さくして再計測する。貪欲の方が安定していれば、そのまま `a` を提出できる。

移行が不安なら幅を一時的に 1 にして、同じ seed で `a` と `beam` を実行する。標準の貪欲ループで候補と順序が毎回同じなら出力は一致する。確認後は幅を戻して再計測する。

## 6. 提出する

`export` が書き出すのは **現在のファイル**。最高点の版を自動で選ぶ機能はない。

- 今の版を使うなら、編集内容を保存する。最後の採点から変更した場合はもう一度実行する。
- 前の版を使うなら、`./scripts/list.sh` の `ID` と `SOLVER` を見る。ID が 2 なら `./scripts/restore.sh 2` で復元する。現在の `src` は退避され、`src` 全体が保存時の状態に戻る。

時間に余裕があれば、用意した入力の範囲で件数を増やして最終確認する。たとえば貪欲を30ケース試すなら `./scripts/run-all.sh a 30`。各ケースの不正出力と実行時間を確認する。`run-all` はソースの版を保存しない。

提出する方のコマンドを **1つだけ** 実行する。

| 提出するコード | コマンド | 提出用ファイル |
| --- | --- | --- |
| 初期解・貪欲 | `./scripts/export.sh a` | `submit/a.rs` |
| ビーム | `./scripts/export.sh beam` | `submit/beam.rs` |

1. `Copied to clipboard.` と表示されたら、AtCoder の提出画面に貼り付ける。
2. 提出する版と、冒頭のコメントに `https://github.com/yiwiy9/ahc-rust/tree/main/templates` があることを確認する。識別コメントが残っていれば、`export` が抜けた URL を提出用コードに補う。
3. 問題と提出言語（Rust）を確認して、AtCoder の画面で提出する。`export` だけでは送信されない。提出結果を確認してから次の実験に戻る。

短期 AHC では[公式ルール](https://info.atcoder.jp/entry/short-ahc-llm-rules-ja)に従い、AI を使って用意したコードが開始前に[公開先](https://github.com/yiwiy9/ahc-rust/tree/main/templates)で読めることを確認する。開催中は問題の考察・実装・デバッグなどに生成 AI を使わない。

## 困ったとき

| 症状 | 確認すること |
| --- | --- |
| `contest already exists` | `new` を繰り返さず、作成済みのフォルダに移動する。`src/bin/a.rs` を上書きしない。 |
| `./scripts/…` が見つからない | `pwd` で現在地を確認する。`new` は `ahc-rust` 直下、`build` 以降は `ahc.toml` があるフォルダで実行する。 |
| 入力が見つからない | `tools/in/` のファイル数と seed を確認する。`run-one` の末尾は 0 始まりの番号、`save` と `run-all` の末尾は件数。 |
| `候補が空です` | 止まった手番の `i` と状態を `eprintln!` で確認し、手数と `choices` が返す候補を見直す。 |
| `beam.rs` がすでにある | 幅だけ変えるなら `const WIDTH` を編集する。貪欲から作り直す場合は既存の `beam.rs` を `beam_old.rs` など未使用の名前に変えてから `beam.sh` を実行する。 |
| テンプレートの URL が見つからない | `samples/lite.rs` の冒頭2行を編集中のファイルに戻し、もう一度 `export` する。 |
| コピーできなかった | `Exported:` に続くパスを開き、提出用ファイルの中身を手動でコピーする。 |
