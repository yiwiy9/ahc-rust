# AHC Rust Workspace

短期AHCの実装・ローカル採点・比較・保存を行うworkspaceです。競技中の操作はAIや配信環境に依存しません。

テンプレートや開発用コードの整備にはAI支援を利用しています。実行スクリプトと生成される解法には、AIサービスへ問い合わせる機能はありません。各コンテストの保存コードと、終了後に整備した汎用テンプレートは別のファイルとして管理しています。

## 最初に開くもの

VS Codeでは **ahc-rustフォルダ単体** を開きます。コンテスト中に編集するのは `contests/<ID>/src/bin/a.rs`。入出力・State・探索関数を一枚にまとめています。探索部分も自由に変更できます。

**[初見の問題を State で解く手順](docs/contest-day.md)** を開いてください。本番も未挑戦の過去問も、作業フォルダの作成、最初の提出、貪欲の比較、ビームへの移行まで同じ流れです。

- [過去問サンプルと実験手順](docs/first-contest-guide.md) で State の実装例を確認できます。
- [探索ガイド](docs/strategy-guide.md) ではビーム、乱択、焼きなましを扱います。
- [環境と検証](docs/environment.md) にエディタ・依存・開発用チェックをまとめています。

## 普段使うコマンド

日常操作は `./scripts/...` に統一します。`ahc` はスクリプトが呼ぶ内部CLIで、同じ操作を二通り覚える必要はありません。

問題公開後、リポジトリ直下で `ahcNNN` を対象のコンテスト ID に置き換えます。

```sh
./scripts/new.sh ahcNNN
cd contests/ahcNNN
./scripts/build.sh a
```

初回ビルドで公式ツールと入力を準備します。`src/bin/a.rs` は intro-heuristics A の例です。上から「変更1〜5」に沿って、入出力、1手と状態、候補、更新、評価を自分の問題に合わせます。`main` と共通処理はそのまま使えます。

実装後は同じフォルダで必要なコマンドを実行します。

```sh
./scripts/run-one.sh a 0          # releaseで1ケース・採点・可視化
./scripts/debug.sh a 0            # 検算とバックトレース
./scripts/run-all.sh a 10         # seed 0〜9を逐次計測
./scripts/save.sh a greedy-v1 10  # 採点し、その時点のソースと結果を保存
./scripts/export.sh a            # submit/a.rsへ保存し、クリップボードにもコピー
```

引数は **bin名 → seed / 件数**。`build.sh a` でビルドだけもできます。実行時にも自動ビルドするため、毎回buildを挟む必要はありません。並列比較は同じ入口の `./scripts/run-all.sh a 10 --parallel --threads 4` で選べます（事前に `./scripts/install-pahcer.sh` が必要）。

保存は同期実行です。成功表示を確認してから次の案へ進みます。単なるrunではソースの版は保存されません。一覧・比較・復元は `list.sh`・`compare.sh <左ID> <右ID>`・`restore.sh <ID>`。復元前のソースは自動退避します。

## 貪欲からビームへ

`a.rs` に採用した貪欲を置き、保存した名前が `greedy-v1` の場合は次のように比較します。

```sh
./scripts/beam.sh a 30
./scripts/run-one.sh beam 0
./scripts/save.sh beam beam30 10
./scripts/compare.sh greedy-v1 beam30
```

`src/bin/beam.rs` が新しい1枚として作られます。`a.rs` は残ります。幅は `const WIDTH`、[Zobrist ハッシュによる重複排除](docs/contest-day.md#任意で重複を減らす) は `mod beam_config` で変えられます。通常ビームでは経路ごとに完成手数が違っても構いません。

`./scripts/export.sh beam` は提出用のコードを書き出します。貼り付け後に冒頭の[テンプレートの URL](https://github.com/yiwiy9/ahc-rust/tree/main/templates) を確認し、Web で提出します。

## サンプルを参照するとき

- State 版の [AHC071](examples/state/ahc071.rs)・[AHC073](examples/state/ahc073.rs) と [実験手順](docs/first-contest-guide.md) があります。解答例を含みます。
- 生成先の `samples/complete/greedy.rs` に軽量評価・検算・`undo` の例、`samples/README.md` に乱択や焼きなましの追加手順があります。
- `solve` のループから始める [lite の手順](docs/lite-rehearsal.md) と [以前のサンプルと実測値](docs/lite.md) も引き続き使えます。

## 過去コードと共通lib

過去のAHCは `contests/`、共通libとABCは `references/` から `⌘⇧F` で検索できます。別端末での初回だけ `python3 scripts/setup-references.py` でリンクを作ります。元の変更はそのまま反映され、日常の同期は不要です。

共通libの実体はABC側の `atcoder-rust/src/lib/src` 一つだけです。solverのCargo依存にはせず、必要な実装をコピーします。スニペットは `⌃Space` から挿入でき、共通lib更新後だけ `./scripts/sync-vscode-snippets.sh` で再生成します。

新しいcontestはrust-analyzerへ自動登録します。手動削除後の整理は `./scripts/vscode-sync.sh`。生成物、計測結果、作業snapshotはGit管理せず、保存した解の検索用断面は `solutions/` に残します。

配信環境は別repoの `ahc-studio`。競技環境は確定した `results/latest.json` を出力し、配信環境が読みます。
