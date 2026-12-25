# 初見の問題を lite で解く手順

本番も未挑戦の過去問も同じ手順で進める。**まず入出力を決めて、`solve` に普通の貪欲を書く。** 手順1〜3で動く解を作り、[手順6](#6-提出する)で初回提出する。その後は手順4で貪欲を改良する。ビームを試したくなったら手順5へ進む。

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

## 2. 入出力を決めて solve に貪欲を書く

`src/bin/a.rs` を開く。中身は intro-heuristics A の動く例。冒頭の URL と `// AHC_LITE_V1` は残して、次の2か所を今回の問題に合わせる。

### 変更1　問題文から入出力を決める

1. `Input` に読み込むデータをまとめる。`main` の `input!` と `let input = …` も合わせて書き換える。
2. `Output` に**答え全体**の型を書く。例えば番号の列なら `type Output = Vec<usize>;` でよい。`main` の `let output = solve(&input);` の後で問題文の形式に整えて出力する。

この段階で決めるのは、何を受け取って何を返すかまで。**出力の1行と、解法の1回の判断は別々に決められる。** `Action` や `State` はまだ要らない。入出力を変えると例の `solve` は一時的にコンパイルできなくなるので、そのまま変更2へ進む。

### 変更2　solve の中に普通のループを書く

`fn solve(input: &Input) -> Output` の中身を自分の解法に置き換える。まずは有効な答えを1つ返せればよい。途中の情報はローカル変数に置き、`for` や `while` の中で次の3つを空行で分けておく。

| ループの中でやること | 後でビームを試すとき |
| --- | --- |
| ① 候補を出し、それぞれを評価する | `choices` に移す |
| ② どれを採用するか1つ選ぶ | ここを探索に任せる |
| ③ 採用した分だけ変数を更新し、答えに記録する | 更新は `apply` に移し、手の記録は探索に任せる |

**比較中の候補が、次の候補の評価に影響しないようにする。** 迷ったら「②で別の候補を選んでも、同じ③で更新できるか」を確認する。これができていれば、まずは関数に分けなくてよい。最後に `solve` から答えを返して手順3へ進む。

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

`solve` で候補の作り方や評価の仕方を1つ変える。入出力や更新はそのままにすると、点差の理由を追いやすい。例えば「今までの候補に1つ加える」と「評価の重みを変える」は別々に試す。

```sh
./scripts/save.sh a greedy 10
./scripts/compare.sh first greedy
```

`compare` に渡すのは保存名。`improvement` が正なら、同じ10ケースの平均で後の案が改善した。たとえば seed 7 だけ遅いときは `./scripts/run-one.sh a 7` で見直す。次の実験は `greedy2` などの別名で保存し、同じ件数で比べる。

採用する貪欲を `a.rs` に戻したいときは[手順6の復元方法](#6-提出する)を使う。ビームに進まず、ここで提出してもよい。

## 5. ビームを試すときだけループを整理する

**毎回どの候補を残すかで迷い、いくつか先まで進めて比べたい**ときに試す。lite のビームはどの経路も同じ手数で完成する構築用。手数が経路によって変わる場合は、今のループのまま手順4や手順6に進んでよい。

`beam.sh` が自動で行うのは、貪欲のファイルを複製して探索を差し替えるところ。**自分で分けるのは①の候補と評価、③の更新。** `Input`、`Output`、`main` はそのまま使う。

### 動いたループを見て型を決める

まず採用する手が決まった行を探し、その後で何を更新しているかを見る。今ある変数をそのまま使い、複数あればタプルや構造体にまとめる。

| ループを見て確認すること | 置き場所 |
| --- | --- |
| 今回、何を選んだか。何が分かればその更新を再現できるか | `Action` |
| 今回の更新で変わり、次の判断にも必要なものは何か | `State` |
| 今回の候補を比較する間だけ必要なものは何か | そのままローカル変数 |

最初の intro の例なら、②で選ぶ `k` が `Action`、③で更新して次の①で読む `last` が `State`、今回の候補一覧 `moves` はローカル変数になる。手番 `i` は 0 から渡され、選んだ手の列は `greedy` が記録する。出力にしか使わない履歴を `State` にも持たせる必要はない。

### 候補の列挙と更新を切り出す

`samples/lite.rs` は、最初の例をこの形に分けた見本。横に開き、`src/bin/a.rs` で作業する。見本の `greedy` は関数ごとそのままコピーできる。通常ビームなら `undo` と、取り消すための旧値は不要。

1. **①を `choices` へ。** 1つに絞る直前の候補を `Vec<(i64, Action)>` で返す。標準の貪欲は大きい値を優先し、同点なら先頭を選ぶ。ビームは値を足していくので、各手の評価は今回の増分にする。
2. **③の更新を `apply` へ。** 選んだ1手で `State` を更新する。貪欲とビームに共通の工夫はこの2関数に置く。`greedy` のループ内だけに書いた処理はビームでは実行されない。
3. **`solve` から呼ぶ。** 自作のループを `let answer = greedy(input, turns, initial);` に置き換える。`turns` は手数、`initial` は初期状態。戻り値は `Vec<Action>`。`Output` と同じ型なら `answer` をそのまま返し、違う場合は `solve` の最後で変換する。

### 貪欲が変わっていないことを確認してビームを作る

まず整理後の貪欲を `split` として保存する。`greedy` は手順4で採用した保存名に合わせる。

```sh
./scripts/save.sh a split 10
./scripts/compare.sh greedy split
```

同じ入力なら毎回同じ手を選ぶ実装で点数が変わった場合は、候補の順番、同点処理、状態の更新を先に確認する。`State` と `Action` を複製できるようにし（自作の構造体なら `#[derive(Clone)]`）、ビーム版を作る。

```sh
./scripts/beam.sh a 30
./scripts/run-one.sh beam 0
./scripts/save.sh beam beam30 10
./scripts/compare.sh split beam30
```

`30` はビーム幅の例。生成された `src/bin/beam.rs` は作成時点のコピーで、`a.rs` と別々に編集できる。幅を変えるときは `beam.rs` の `const WIDTH` を編集する。

得点が伸びても実行時間が制限に近ければ、幅を小さくして再計測する。貪欲の方が安定していれば、そのまま `a` を提出できる。

移行が不安なら幅を一時的に 1 にして、同じ seed で `a` と `beam` を実行する。標準の貪欲ループで候補と順序が毎回同じなら出力は一致する。確認後は幅を戻して再計測する。

### 任意で重複を減らす

同じような状態でビームの枠が埋まるときに試す。初期設定はオフ。**生成した `src/bin/beam.rs` で `mod beam_config` を検索**し、`STATE_HASH` を決めて `DEDUP` を `true` にする。差分版の `src/bin/edge.rs` でも設定は同じ。貪欲や生成コマンドはそのままでよい。

例えば `samples/lite.rs` の `State` は `[usize; 26]`。最初の3要素だけを Zobrist ハッシュに使い、同じキーを1件まで残すなら、次の3行に書き換える。

```rust
pub const DEDUP: bool = true;
pub const MAX_PER_HASH: usize = 1;
pub const STATE_HASH: Option<fn(&State) -> u64> = Some(|s| zobrist::hash(&s[..3]));
```

`s` は **1手進めた後** の `State`。配列全体なら `Some(|s| zobrist::hash(s))`、構造体の `Vec<usize>` のフィールドなら `Some(|s| zobrist::hash(&s.values))` のように自分の型に合わせる。連続しない項目は `zobrist::key(項目番号, 値)` を項目ごとに作り、`^` でつなげる。項目番号は重複させない。

同じ深さの全候補を評価順に見て、同じキーは `MAX_PER_HASH` 件まで残す。同点は生成順。幅が埋まるか候補が尽きるまで次の候補を調べ、次の深さでは件数をリセットする。**一部だけを使うと、その部分が一致する別の状態もまとめる。** 64ビットのハッシュが偶然一致した場合も区別しない。

手順5で保存した `beam30` と同じ幅・同じ入力で、得点と時間の両方を比べる。

```sh
./scripts/save.sh beam dedup1 10
./scripts/compare.sh beam30 dedup1
```

次は `MAX_PER_HASH` を 2 に変えて `dedup2` として試せる。`DEDUP` を `false` に戻せば、キーの定義を残したままオフにできる。

<details>
<summary>ハッシュの計算が重いときだけ差分更新する</summary>

`State` に `hash: u64` を持たせ、初期値を `zobrist::hash(&values)` で計算する。`STATE_HASH` は `Some(|s| s.hash)` にする。`apply` で配列の1要素を変えるたびに、変更前の値を使って次のように更新する。

```rust
let old = state.values[i];
state.hash = zobrist::replace(state.hash, i, old, new);
state.values[i] = new;
debug_assert_eq!(state.hash, zobrist::hash(&state.values));
```

対象が一部なら、その項目だけを初期化・更新・検算に含め、同じ項目番号を使う。差分ビームでは `undo` でも `new` と `old` を逆にして戻す。`./scripts/debug.sh edge 0` で復元を確認する。

</details>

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
