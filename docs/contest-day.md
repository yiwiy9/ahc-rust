# 初見の問題を State で解く手順

本番も未挑戦の過去問も、このページと **`src/bin/a.rs` 1枚** で進める。初めて開くときは手順1から。途中からなら、今の状況に合う行へ進む。

| 今の状況 | 次にやること |
| --- | --- |
| 最初の貪欲が書けた | [手順3で1ケース確認し、`first` として保存](#3-1ケース動かして初期解を保存する)。有効な解を確保したら[手順6で初回提出](#6-提出する) |
| 貪欲を改善したい | [手順4で候補・同点時の優先順・評価を1つずつ比較](#4-貪欲を変えて比べる) |
| 採用した貪欲で複数の手を残したい | [手順5で `a.rs` を残してビームを生成](#5-貪欲を残してビームを試す) |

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

**自作の補助関数は `new` と同じ `impl State` に追加する。** 参照だけなら `&self`、更新するなら `&mut self` を受け取る。`impl ConstructiveState for State` には探索から呼ばれるメソッドを書き、そこから `self.関数名(...)` で補助関数を呼ぶ。

`Output` に手順を `Vec<Action>` で持つなら、`mod problem` 内で `use crate::constructive_state::Action;` を追加する。`advance` は `&Action` を受け取るので、記録するときは例えば `self.output.actions.push(action.clone());` と書く。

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
2. `input=` と `output=` で今回のファイルを確認する。下の手順で公式の Web 版に貼り付けて動きを見る。
3. 実行時エラーは `./scripts/debug.sh a 0` で同じ入力を調べる。調査用の表示は `eprintln!` にする。時間は release の `run-one` で測る。

### 公式の Web ビジュアライザに貼り付ける

`./scripts/web.sh` で `ahc.toml` の `web_visualizer_url` を開く。初期設定で問題ページが開いたら、そこから Web 版へ進む。設定を Web 版の URL に置き換えると、次回から直接開ける。

**同じ入力で貪欲を試し直すときは、Output だけ貼り替える。** Mac では `run-one.sh` の末尾に出た `pbcopy` の行を1つずつ実行し、対応する欄で ⌘A → ⌘V を押す。

| 貼り付け先 | `a` の seed 0 をコピーするコマンド |
| --- | --- |
| Input | `pbcopy < tools/in/0000.txt` |
| Output | `pbcopy < out/a/release/0000.txt` |

入力が Seed から生成でき、手元と同じなら Input の貼り付けは省略できる。`debug.sh` の出力は `out/a/debug/0000.txt`。ローカルの可視化を開く場合は `visualization=` が出た後に `./scripts/vis.sh a 0` を使う。

### 初期解を保存する

問題がなければ seed 0〜9 で採点し、ソースと結果を `first` という名前で保存する。

```sh
./scripts/save.sh a first 10
```

`Saved snapshot` が出るまでソースを変更しない。各ケースで有効な出力になり、時間に余裕があれば[手順6](#6-提出する)で `a` を一度提出する。

## 4. 貪欲を変えて比べる

**練習の目安は、可視化で気づいたことを1つ試し、その結果から次の変更を決めること。** まずはこれを2周してみよう。2周目は、1周目で採用した貪欲から始める。

### ① どの判断が気になったか

最初の貪欲は「毎回、何を優先するか」を一言で説明できるものにする。手順3で見た seed 0 で、まず **「自分ならここで別の手を選ぶ」と思う場面を1つ** 探す。

- 終盤で急に苦しくなるなら、いつから選択肢が減ったかをさかのぼる。
- 同じ作業のやり直しや、特定の場所への偏りがあれば、最初にそれが起きた場面を見る。

違和感がなければ、処理順を自由に決められる場合に順と逆を試してみる。最初に選択が分かれた場面と、その影響が見え始めた場面を探す。

### ② 理由を予想して、1か所だけ変える

その場面で「選んでほしかった手は候補にあったか」を確かめる。画面から分からなければ、該当する手番の候補と評価値だけを `eprintln!` で出し、`run-one` の `log=` に表示されたファイルを見る。

| 観察したこと | 次に試すこと |
| --- | --- |
| 選んでほしい手が候補にない | `legal_actions` にその候補を加える |
| 候補にはあるが、評価で負ける | `evaluated_value` で見落としている要素を1つ試す |
| 同点のどちらを選ぶかで後の結果が変わる | 同点のときの優先順位だけを変える |
| まとめた操作の途中で選び直したい | `Action` をそこで区切れるか考える |

**すぐ試せる実験**として、変更3の `REVERSE_TIES` を `false` から `true` にしてみる。候補を全部作った後で列挙順を逆にするので、標準の貪欲で選択が変わるのは最高評価の手が複数あるときだけ。処理対象そのものを逆順にしたい場合は、対象を決める箇所を変える。

ほかの工夫も、候補を加えるなら変更3に `const ADD_CANDIDATE: bool = false;`、評価の重みなら変更5に `const WEIGHT: i64 = 10;` のように置き、使う箇所から参照する。まず片方だけ変えて同じ入力で比べる。`solve_greedy` の中だけに書いた処理はビームに引き継がれない。

例えば会議室の割り当てで、最後に大人数の会議を入れられなかったとする。さかのぼると、先に割り当てた少人数の会議では大部屋と小部屋が同点で、大部屋を選んでいた。そこで「同点なら小部屋を優先すると、最後の会議も入るはず」と予想して試す。**点数を見る前に、どの場面がどう変わるはずかを決めておく。**

### ③ 同じ場面と、ほかの入力で確かめる

変更前の場面をメモかスクリーンショットに残す。変更後は同じ seed で再実行し、成功したら Web 版の Output を貼り替える。変更前の画面を別タブに残しておくと見比べやすい。

```sh
./scripts/run-one.sh a 0 && pbcopy < out/a/release/0000.txt
```

狙った場面は変わったか。別の場所にしわ寄せが出ていないか。確認してから、手順3で保存した `first` と同じ10ケースを比べる。軽量評価の `evaluated_value_after` を追加した場合は、`debug.sh` で更新後の評価との一致も検査する。

```sh
./scripts/debug.sh a 0
./scripts/save.sh a greedy 10
./scripts/compare.sh first greedy
```

`compare` に渡すのは保存名。`improvement` が正なら平均で後の案が改善した。共通の seed で改善・同点・悪化した件数も出る。**「最大改善」「最大悪化」が出たら、その seed を1つずつ見直す。** 例えば `seed=0007` なら `./scripts/run-one.sh a 7` で今の版を再実行する。平均が上がっても、悪化した入力に注目すると次に試すことが見つかりやすい。

### ④ 採用する版を決めて、もう1周する

「seed ＿＿ の ＿＿ が気になった。＿＿ を変えたら ＿＿ になった。次は ＿＿ を確かめる」と1行で振り返る。予想が外れた場合も、何が変わらなかったか分かれば次の実験を決められる。

`greedy` を採用したら、次の変更を `./scripts/save.sh a greedy2 10` で保存し、`./scripts/compare.sh greedy greedy2` で比べる。見送ったら[手順6の復元方法](#6-提出する)で `first` に戻してから次の案を試し、`./scripts/compare.sh first greedy2` で比べる。

## 5. 貪欲を残してビームを試す

**`a.rs` が採用したい貪欲の状態なら、コードを貼り直す作業は不要。** 次の3点を確認する。

- `main` に `let state = solve_greedy(&input, State::new(&input));` が1か所あり、冒頭の識別コメントが残っている。
- `legal_actions` で比較したい手を複数返せる。毎回1手だけに絞って返すと、幅を増やしても探索は分岐しない。
- `evaluated_value` は別の親から来た状態同士でも比べられる値になっている。増分で採点するなら `advance` で足し込み、ここでは累積値を返す。

`beam.sh` が読むのは**ディスク上の `a.rs`**。以前の版を採用する場合は[復元](#6-提出する)しておく。以下の `greedy` は手順4で採用した保存名に置き換える。

```sh
./scripts/beam.sh a 30
./scripts/run-one.sh beam 0
./scripts/save.sh beam beam30 10
./scripts/compare.sh greedy beam30
```

`30` はビーム幅の例。**`src/bin/beam.rs` も1枚で完結する。** 作成時点の `a.rs` を複製して探索を差し替える。元の `a.rs` は残り、その後の編集は互いに同期しない。幅は `beam.rs` の `const WIDTH` で変える。時間に余裕がなければ幅を下げて再計測する。

移行を確認したいときは `WIDTH` を一時的に `1` にして、`./scripts/run-one.sh a 0` と `./scripts/run-one.sh beam 0` を実行する。候補・順序・評価が毎回同じなら `cmp out/a/release/0000.txt out/beam/release/0000.txt` は何も表示せずに終わる。確認後は幅を戻してから再計測する。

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
