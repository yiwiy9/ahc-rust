# __CONTEST_ID__

**編集するのは `src/bin/a.rs` 一枚です。** buildやrunで上書きしません。

`--lite` で作ったら、[初見の問題を解く手順](../../docs/lite-rehearsal.md) を開きます。`./scripts/build.sh a` が済んでいれば手順2から進めます。変更1で `Input`・`Output` と `main` の読み書きを決め、変更2で `solve` に貪欲を書きます。ビームを試したくなったら `samples/lite.rs` と手順5を参照してください。

通常版は「変更1〜6」が目印です。解答例を指定して作った場合は [同梱サンプルの手順](../../docs/lite.md) を参照してください。

採点設定は必要に応じて `ahc.toml` を変更します。公式得点が小さいほどよい場合の `score_direction` は `minimize`。これは探索内の評価値の符号とは別の設定です。

## いつもの操作

```sh
./scripts/run-one.sh a 0
./scripts/debug.sh a 0
./scripts/run-all.sh a 10
./scripts/save.sh a greedy-v1 10
./scripts/export.sh a
```

bin名→seed / 件数の順。run時にビルドするため、事前のbuildは不要です。`./scripts/build.sh a` はビルドだけしたいときに使います。

`save` は採点と保存が終わるまで待ちます。成功表示後に次の案へ進みます。`run-one` / `run-all` だけではソースの版は保存しません。`export` は現在のファイルから提出コードを作り、クリップボードにもコピーします。

## 通常版で別案を試す

以下の追加サンプルは通常版に含まれます。`--lite` で作った場合は「保存・可視化」へ進みます。

```sh
cp -n src/bin/a.rs src/bin/beam.rs
# samples/beam.rsを末尾へ貼り、mainをコメントどおり変更
./scripts/run-all.sh beam 10
```

手で複製してもCargoが認識するので登録不要です。自作の入出力・Stateは引き継ぎます。[サンプルの使い方](samples/README.md) に乱択・ビーム・焼きなましの手順があります。`samples/complete/` にはintroで動く完成例もあります。

## 保存・可視化

```sh
./scripts/list.sh
./scripts/compare.sh 1 2
./scripts/restore.sh 1
./scripts/vis.sh a 0
./scripts/web.sh
```

復元前のソースは自動退避します。可視化・ログのパスは実行結果にも表示します。並列比較は `./scripts/run-all.sh a 10 --parallel --threads 4`（pahcerの事前準備が必要）。

詳しくは[当日手順](../../docs/contest-day.md)、[初回ガイド](../../docs/first-contest-guide.md)、[探索ガイド](../../docs/strategy-guide.md)。
