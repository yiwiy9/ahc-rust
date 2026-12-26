# 探索の追加

[当日の手順](../../../docs/contest-day.md)の変更1〜5ができれば、通常ビームに進めます。`--lite` で作った場合は [lite の手順5](../../../docs/lite-rehearsal.md#5-ビームを試すときだけループを整理する) に沿って `choices` と `apply` を切り出します。`lite.rs` はその見本です。

## ビームを作る

```sh
./scripts/beam.sh a 30
./scripts/run-one.sh beam 0
```

貪欲版を残し、探索を差し替えた `src/bin/beam.rs` を作ります。`beam_config` の `WIDTH` で幅を変え、必要なら[同じキーの候補数を制限](../../../docs/contest-day.md#任意で重複を減らす)できます。ビーム用のファイルはコマンドが読み込むので手で貼る必要はありません。

- State 版の通常ビームと履歴版は、異なる手数の完成解を比較できます。完成解は最良の1件を保管して、未完成の経路を続けます。
- 大きな状態を毎候補コピーするのが重ければ、`samples/complete/greedy.rs` の `evaluated_value_after` を参考にします。`debug.sh` で通常の更新と照合し、時間は release で測ります。
- 差分版は全経路が同じ深さで終わるときに使えます。`State` に `PartialEq` と `pub fn undo` を用意して `./scripts/beam.sh a 30 --edge` を実行します。`./scripts/debug.sh edge 0` で1手前の状態の復元を検査します。
- lite で生成した場合は通常ビームも固定手数です。`lite_beam.rs` と `lite_edge.rs` が使われます。以下の追加サンプルは State 版に含まれます。

## 他の探索を追加する

貪欲版を別の名前で複製して、**生成したコンテスト内の** `samples/*.rs` の該当部分を末尾へ貼ります。手で複製したファイルも Cargo が自動認識します。リポジトリ直下の `templates/` は生成元です。

```sh
cp -n src/bin/a.rs src/bin/random.rs
# samples/random_search.rs を末尾へ貼り、冒頭のコメントに合わせて main を変更する
./scripts/run-one.sh random 0
```

| 追加部分 | 内容 | 変更箇所 |
| --- | --- | --- |
| `beam_fast.rs` | 採用手の履歴を最後に再生するビーム | `solve_greedy` の1行 |
| `random_search.rs` | 評価上位 K 候補から乱択し、複数回構築 | `solve_greedy` の1行 |
| `local_search_direct.rs` | 完成解を1か所変更する焼きなまし | `main` 冒頭で時刻を記録し、貪欲の出力を `improve` へ渡す |
| `local_search_rebuild.rs` | パラメータ変更後に解を再構築する焼きなまし | 同上 |

ビームの呼び出しを自分で変えるときは `beam::solve_beam_by_key(&input, State::new(&input), 100, 1, |s| s.hash)` のように指定できます。`100` が幅、`1` が同じキーで残す件数、最後の引数は1手進めた状態からキーを返す関数です。キーは `Eq + Hash` が必要です。

差分版の `edge_beam::solve_edge_beam_by_key` と履歴版の `beam_fast::solve_beam_fast_by_key` も同じ引数です。それぞれのモジュールに `zobrist` があります。通常版と履歴版ではキーが重なると候補の追加コピーが発生するため、得点とあわせて時間を確認してください。

焼きなましは **近傍の表現・更新・評価を問題に合わせて変更** します。サンプルのdirectは「開催する種類を1日だけ変える」、rebuildは「その日に評価上位何番目を選ぶかを変え、全日程を再構築する」例です。後者は遅くても正しい再構築を示すための実装です。山登りにする場合は `Acceptance::HillClimbing` へ変更します。

## 自分の問題へ適用するときに変える場所

入出力と ConstructiveState を自分の問題に合わせた後は、次の箇所を変更します。焼きなましの追加部分に含まれる `mod checks` は、問題に合わせて置き換えます。

| 探索 | そのまま使う部分 | 問題に合わせて変える部分 |
| --- | --- | --- |
| ビーム | 自作の構築State、候補評価と上位選抜のループ | `beam_config` の幅・重複排除 |
| 乱択貪欲 | 自作の構築State、上位K候補からの抽選・最良解保持 | mainの呼び出し・試行回数・K・乱数seed |
| directの山登り／焼きなまし | 採否・冷却・時間管理・最良解保持のengine | stateのOutputや評価関数への参照、Move、propose_move、apply_move、undo_move、debug_validate。最後に時間・温度 |
| rebuildの山登り／焼きなまし | 同じ局所探索engine | stateの型・評価関数へのimport、Parameters、ranked_actions、初期解をParametersへ変換するnew、construct_output、Move、更新・取り消し・検算。最後に時間・温度 |

焼きなましのサンプルは「変更操作まで自分の問題に合っている」ものではありません。introで動く近傍を見ながら、変更する対象と評価を差し替えて使う例です。採否・温度・時間管理のループは書き直す必要がありません。

rebuildの `ranked_actions` はintroのAction.contestを使う補助関数です。自分のActionに合わせて変更し、別の再構築方法にするなら削除します。使わなくなったintro固有の補助関数やimportも残さないでください。

迷ったらdirectから始めます。全体再計算でも正しく動かし、debugでapply→undo後に状態全体が戻ることを確認してから差分評価へ進みます。変更した後に後半を作り直す表現ならrebuildを使います。

## 完成例を先に動かす

`complete/` の各ファイルは、introの入出力・State・mainも含む自己完結した例です。

```sh
cp -n samples/complete/local_search_direct.rs src/bin/sa_intro.rs
./scripts/run-one.sh sa_intro 0
```

これはintro用です。別問題へ取り組んでいるときに完成例を丸ごと使うと入出力もintroへ戻るので、自分の解へ追加する場合は上の追加部分を使います。

乱数seedは42。乱択構築の反復数・上位候補数はmainで指定します。局所探索は通常1,800msまで、再現確認は次のように固定反復数で実行できます。

```sh
AHC_ITERATIONS=100 ./scripts/debug.sh sa_intro 0
AHC_SAMPLE_DELTAS=1 AHC_ITERATIONS=10000 ./scripts/run-one.sh sa_intro 0 --no-vis
```

サンプル内の温度はintroの例です。改悪幅を測り、問題に合わせて変更します。入力や初期解生成にも時間がかかるため、時間制限には余裕を持たせます。
