# 初見の問題を State で解く手順

本番も未挑戦の過去問も、このページと **`src/bin/a.rs` 1枚** で進める。まず手順1〜3で有効な解を作り、[手順6](#6-提出する)で初回提出する。その後は貪欲を変えて比べる。複数の候補を残して先を見たくなったら手順5へ進む。

初めて使う環境では、開始前に `ahc-rust` 直下で `./scripts/doctor.sh` を実行して `Ready.` を確認する。短期 AHC では[公式ルール](https://info.atcoder.jp/entry/short-ahc-llm-rules-ja)を読み、使うテンプレートが開始前に[公開先](https://github.com/yiwiy9/ahc-rust/tree/main/templates)で読めることを確認する。

## 1. 作業フォルダを作る

問題公開後、VS Code で `ahc-rust` フォルダを開く。直下で、次の2か所の `ahcNNN` を問題ページの URL の `/contests/` に続く ID に置き換える。先頭のゼロも残す。

```sh
./scripts/new.sh ahcNNN
cd contests/ahcNNN
./scripts/build.sh a
```

`new` は初回だけ。**以降は `ahc.toml` があるフォルダで実行する。** 初回ビルド中に、入力、出力、不正解になる条件、得点の向き、制限時間を確認する。公式得点が小さいほどよいときだけ `ahc.toml` の `score_direction` を `"minimize"` に変える。

`src/bin/a.rs` と `tools/in/0000.txt` が揃えば準備完了。初期コードは intro-heuristics A の例なので、今回の入力で実行するのは手順2の後。取得に失敗したら[公式ツールを取得できないとき](#公式ツールを取得できないとき)へ。

## 2. a.rs の「変更1」から「変更5」を書く

冒頭の URL と `// AHC_SINGLE_FILE_TEMPLATE_V1` を残す。`main` は入出力と探索をつないでいる。まずはそのままで、下の5か所を上から置き換える。**「ここから共通処理」より下は触らずに貪欲とビームを試せる。**

### 変更1　入出力

`mod problem` の中で、`Input` と `read_input` を問題文の入力に合わせる。`Output` には答え全体の型を置き、`print_answer` で指定の形式に直す。添字の基準や出力する個数もここで確認する。入出力だけを変えた直後は古い例と型が合わなくてよい。

### 変更2　1手と状態

まず貪欲で1回だけ判断する場面を考える。迷ったら「今回は何を選ぶか」「選んだ後に何を書き換えるか」をコメントに1行ずつ書く。最初は仮決めでよい。

| 問い | 書く場所 | 初期コードの例 |
| --- | --- | --- |
| 今回どれを選ぶか。何が分かれば更新を再現できるか | `Action` | 今日の開催種別 |
| 次の判断まで何を持ち越すか | `State` | 途中の日程、最終開催日、ここまでの満足度 |
| 最初に何を持つか | `State::new` | 空の日程と初期値 |
| もう答えを返せるか | `is_complete` | 全日分を決めたか |
| 完成した状態から何を返すか | `into_output` | 日程だけを取り出す |

**1手は次に選び直したくなるところまで。** 出力の1操作で判断するなら1操作を、いくつかの操作をまとめて選ぶならそのまとまりを `Action` にできる。途中の計算だけに使う値はローカル変数に置く。入力は `&Input` で渡される。

### 変更3〜5　貪欲を動かす

1. **候補を出す**　`legal_actions` で今試したい手を `Vec<Action>` として返す。まずは必ず進める1候補だけでもよい。`is_complete` が `false` の状態には必ず候補が必要。
2. **選んだ手を反映する**　`advance` で途中の状態を更新し、出力に必要な手を記録する。1手進むたびに終了へ近づくことを確認する。
3. **更新後の状態を比べる**　`evaluated_value` は今の状態全体の評価値を `i64` で返す。大きい方がよく、最小化なら例えば `-cost` を使う。候補が1つなら、まず `0` で最後まで動かしてよい。

`solve_greedy` が各候補を試して、評価が最大の手を1つ選び、`advance` で反映する。同点なら先頭を選ぶ。**ビームにも引き継ぎたい工夫は `legal_actions`、`advance`、`evaluated_value` に書く。**

`State` と `Action` は `Clone` を付けて保存する。`PartialEq` は差分ビームを使うときに必要。候補の比較には、標準で「状態を複製 → `advance` → `evaluated_value`」が使われる。高速化や検算の追加例は `samples/complete/greedy.rs` にある。

## 3. 1ケース動かして初期解を保存する

```sh
./scripts/run-one.sh a 0
```

`a` は `src/bin/a.rs`、`0` は入力番号（seed）。実行時に自動ビルドする。

1. `score=`、`time=`、`[vis seed=0000]` などの診断を見る。不正な出力でも点数が出ることがある。
2. `out/a/release/0000.txt` の形式を確認する。`visualization=` が出たら `./scripts/vis.sh a 0` で動きを見る。
3. 実行時エラーは `./scripts/debug.sh a 0` で同じ入力を調べる。調査用の表示は `eprintln!` にする。時間は release の `run-one` で測る。

問題がなければ seed 0〜9 で採点し、ソースと結果を `first` という名前で保存する。

```sh
./scripts/save.sh a first 10
```

`Saved snapshot` が出るまでソースを変更しない。各ケースで有効な出力になり、時間に余裕があれば[手順6](#6-提出する)で `a` を一度提出する。

## 4. 貪欲を変えて比べる

`legal_actions` の候補を増やす、`evaluated_value` の重みを変えるなど、1回に1つ試す。軽量評価の `evaluated_value_after` を追加した場合は更新後の評価と必ず合わせる。`debug.sh` で一致を検査できる。

```sh
./scripts/debug.sh a 0
./scripts/save.sh a greedy 10
./scripts/compare.sh first greedy
```

`compare` に渡すのは保存名。`improvement` が正なら同じ10ケースの平均で後の案が改善した。遅いケースは `./scripts/run-one.sh a 7` のように seed を指定して見直す。次は `greedy2` など別の名前で保存する。

## 5. 貪欲を残してビームを試す

採用する貪欲を `a.rs` に置く。以下ではその保存名を `greedy` とする。

```sh
./scripts/beam.sh a 30
./scripts/run-one.sh beam 0
./scripts/save.sh beam beam30 10
./scripts/compare.sh greedy beam30
```

`30` はビーム幅の例。**`src/bin/beam.rs` も1枚で完結する。** 作成時点の `a.rs` を複製して探索を差し替える。元の `a.rs` は残り、その後の編集は互いに同期しない。幅は `beam.rs` の `const WIDTH` で変える。候補と順序が決定的なら幅1で貪欲と同じ出力になる。

通常ビームは各層で評価順に幅まで絞る。その中の完成解は最良の1件を別に保存し、未完成の経路を続ける。**完成手数が違っても使える。** 各経路が有限手で終了し、完成解同士の評価が比較できるようにする。幅で落ちた候補は保存されない。実行時間も必ず比べる。

### 任意で重複を減らす

同じような状態で枠が埋まったら、生成した `beam.rs` で `mod beam_config` を検索する。初期設定はオフ。例えば intro の `last_held` の先頭3要素を使う場合は、次の3行に書き換える。

```rust
pub const DEDUP: bool = true;
pub const MAX_PER_HASH: usize = 1;
pub const STATE_HASH: Option<fn(&State) -> u64> = Some(|s| zobrist::hash(&s.last_held[..3]));
```

`s` は1手進めた状態。対象の配列や範囲は自分の `State` に合わせる。別のモジュールから読むフィールドには `pub` を付ける。同じ深さの全親を通じて、同じキーを評価順に `MAX_PER_HASH` 件まで残す。一部だけを使うと他の項目が違っても同じキーになる。64ビットのハッシュが偶然一致した場合も区別しない。

```sh
./scripts/save.sh beam dedup1 10
./scripts/compare.sh beam30 dedup1
```

`DEDUP` を `false` に戻せばオフになる。差分更新が必要なら `State` に `hash: u64` を持たせ、最初に `zobrist::hash`、更新時に `zobrist::replace(hash, i, old, new)` を使う。`mod constructive_state` からは `crate::zobrist` で参照する。

### コピーが重い場合の選択肢

- `evaluated_value_after` で1手後の状態全体の値を直接返すと、候補評価用の複製を省ける。`advance` と式を共有し、`./scripts/debug.sh beam 0` で照合する。
- 全経路が同じ手数で完成し、1手を元に戻せるなら、貪欲の `State` に `PartialEq` と `pub fn undo(&mut self, input: &Input, action: &Action)` を用意する。`./scripts/beam.sh a 30 --edge` で `src/bin/edge.rs` ができる。`./scripts/debug.sh edge 0` で履歴やハッシュも含めた復元を検査する。`undo` の例は `samples/complete/greedy.rs` にある。

乱択や焼きなましを試すときは、生成した `samples/README.md` を参照する。

## 6. 提出する

`export` は現在のファイルを書き出す。前の版を使うときは `./scripts/list.sh` で `ID` と `SOLVER` を見て、例えば `./scripts/restore.sh 2` で復元する。現在の `src` は退避され、`src` 全体が保存時の状態に戻る。

最後の変更後に採点し直す。余裕があれば `./scripts/run-all.sh a 30` などで件数を増やし、不正な出力と遅いケースを確認する。提出する行だけを実行する。

| 解法 | コマンド | 提出用ファイル |
| --- | --- | --- |
| 初期解・貪欲 | `./scripts/export.sh a` | `submit/a.rs` |
| ビーム | `./scripts/export.sh beam` | `submit/beam.rs` |
| 差分ビーム | `./scripts/export.sh edge` | `submit/edge.rs` |

1. `Copied to clipboard.` が出たら AtCoder の提出画面に貼り付ける。コピーできなければ `submit/` 内のファイルを開く。
2. 使う版と、冒頭のコメントに `https://github.com/yiwiy9/ahc-rust/tree/main/templates` があることを確認する。識別コメントが残っていれば `export` が抜けた URL を提出用コードに補う。
3. 問題と提出言語（Rust）を確認し、Web で提出する。`export` は送信しない。結果を確認し、時間があれば手順4へ戻る。

## 困ったとき

| 症状 | 確認すること |
| --- | --- |
| `contest already exists` | 作成済みのフォルダで続ける。`new` は上書きしない。 |
| コマンドや入力が見つからない | `pwd` と `tools/in/` を確認する。`new` はリポジトリ直下、以降は `ahc.toml` と同じ場所で実行する。 |
| `a non-complete state must have a legal action` | `is_complete` が偽なのに `legal_actions` が空。止まった状態を `eprintln!` で確認する。 |
| `beam.sh` が呼び出しを見つけられない | 冒頭の識別コメントと `let state = solve_greedy(&input, State::new(&input));` が1か所あるか確認する。 |
| `beam.rs` がすでにある | 幅だけなら `const WIDTH` を変える。新しい貪欲から作り直す場合は `./scripts/beam.sh a 30 --out beam2` とし、以降のコマンドも `beam2` に替える。 |

## 公式ツールを取得できないとき

問題ページのローカル用ツール一式の ZIP の URL をコピーする。次のどちらか一方で `コピーしたURL` を置き換える。

**作業フォルダがある場合**はその中で実行する。作成済みのコードは残る。

```sh
./scripts/tools.sh --url 'コピーしたURL'
./scripts/build.sh a
```

**作業フォルダがない場合**は `ahc-rust` 直下で実行する。lite を選んだ場合だけ `new.sh` の行末に `--lite` を付ける。

```sh
./scripts/new.sh ahcNNN --tools-url 'コピーしたURL'
cd contests/ahcNNN
./scripts/build.sh a
```

`tools/in/0000.txt` を確認して手順2に戻る。

[過去問の実装例と実験手順](first-contest-guide.md)には AHC071・073 の解答例がある。初見の問題を始めるときに開く必要はない。
