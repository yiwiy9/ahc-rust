# エディタ・実行環境

## 開くフォルダ

VS Codeで **ahc-rustフォルダ単体** を開く。`ahc-rust.code-workspace` も同じ一つのフォルダを開く互換入口になっている。コンテストの追加は `./scripts/new.sh ahcNNN`、手動配置後は `./scripts/vscode-sync.sh`。

Explorerの配置:

- `contests/`: 今の実装と、過去AHC・introの実装
- `references/atcoder-lib/`: ABC側の `atcoder-rust/src/lib/src` へのリンク（AHC用の別cloneは持たない）
- `references/abc/`: ABCなど旧環境の実装のシンボリックリンク
- `templates/`: 次のコンテストで生成するテンプレート

`⌘⇧F` で `dedup` などを検索する。範囲を絞る場合は「含めるファイル」に `references/abc/**/*.rs` を指定する。リンクはGit対象外だが、プロジェクトの検索設定で対象に含めている。生成物・公式toolsは検索から除く。

この環境では設定済み。**元ファイルの変更がそのまま見えるので、同期・更新コマンドは不要。** 別端末でcloneしたときだけ、初回にリンクを作る。

```sh
python3 scripts/setup-references.py
```

別の配置では `--abc /path/to/atcoder-rust/src/contest --lib /path/to/atcoder-rust/src/lib/src` を指定する。リンクはローカルのファイルを指し、GitHubと自動同期する機能ではない。普段このMacで更新したABCコードはそのまま見える。別端末で更新した内容のpullが必要な場合も、元リポジトリ側だけでよい。

VS Codeの `references/` 経由では読み取り専用。これはエディタの誤操作防止であり、ファイルシステムの権限制限ではない。ターミナルや別のエディタからリンク先を編集すると元も変わる。元リポジトリの権限は変更しない。提出へ必要な実装はコンテスト側にコピーする。

以前のコピーは、独自編集がないことをハッシュで確認してから `.tools/reference-copy-backup-*/references/` に退避する。旧 `refresh-references.py` もリンク設定を呼ぶだけになっており、元ファイルを書き換えない。

スニペットも従来通り `⌃Space` で利用できる。共通lib更新後は `./scripts/sync-vscode-snippets.sh`。自動候補表示を切っているので、候補が勝手に出ないこととrust-analyzerが動かないことは別。

補完が動かなければ `./scripts/vscode-sync.sh` → VS Codeの `Rust Analyzer: Restart server`。`出力 → Rust Analyzer Language Server` にエラーがないか確認する。保存時はcargo checkを使い、clippyの追加指摘は必要なときに手動実行する。

## 普段使うコマンド

`cd contests/ahcNNN` して実行する。引数の順序は **bin名、seedまたはケース数**。省略すると `a`、seed 0 / 10ケース。

```sh
./scripts/build.sh a
./scripts/run-one.sh a 0
./scripts/debug.sh a 0
./scripts/run-all.sh a 10
./scripts/export.sh a
```

各スクリプトはCargoの差分ビルドを使う。変更がなければ再コンパイルしない。`run-one` はreleaseで実行・採点・可視化、`debug` は検算とバックトレースを有効化する。エラーはターミナルと `results/logs/`、解は `out/` に残る（詳細パスは実行表示）。`run-all` はseed 0から順に計測する。

高速な並列比較が必要になったら `./scripts/run-all.sh a 10 --parallel --threads 4`。こちらはpahcerを使う。本番の時間確認は並列計測だけで判断せず、単独のrelease実行でも確認する。

## テンプレートの入力とState

短い貪欲から始める場合は [lite の手順](lite-rehearsal.md) を参照。`./scripts/new.sh ahcNNN --lite` は入出力と `solve` のひな形を生成する。`--example=ahc071` と `--example=ahc073` はビームにも移行できる [State の解答例](first-contest-guide.md)を用意する。`--lite` を併用すると公式ツールと本番用の初期コードが入る。

新規コンテストの `scripts/` は macOS・Linux では `templates/contest/scripts/` への相対リンク。スクリプトを編集すると他の新規コンテストにも反映される。リンクを作れない環境では従来どおりコピーする。`--lite` では `samples/` に分割例とビーム用の2ファイル、説明だけを残す。仕組みを変更しても作成済みの `src/bin/*.rs` や保存した解は書き換わらない。以下は通常版の説明。

newは生成元を一度だけ結合し、`src/bin/a.rs`一枚を作る。その後のbuild/runで生成し直さない。proconioの型付き入力、Output、ConstructiveState、貪欲とmainが同じファイルに入る。初期実装はintroで動く例なので、新問題ではコメントの「変更1〜5」を置き換える。

`Input`はmainで一つ保持し、探索やStateへ&Inputを渡す。Stateは部分解とキャッシュだけを持ち、Input: Cloneは不要。文字列化は出力時に行う。

初期版は状態を複製して `advance` と `evaluated_value` で候補を評価する。`samples/complete/greedy.rs` は `evaluated_value_after(input, action)` で履歴を複製せずに次の評価値を計算する。debugでは全候補の軽量評価を通常の更新結果と照合する。

ビームは `./scripts/beam.sh a 30` で別ファイルに作る。乱択や局所探索は bin を複製し、`samples/*.rs`の追加部分を貼る。手動複製した名前もCargoが自動認識する。局所探索は完成解を変更する別Stateと近傍が必要。`samples/complete/`はintroの完成例。探索ループもその場で自由に編集できる。

旧コンテストの解法は自動移行しない。旧APIと新APIの一部だけを混ぜる追加は拒否し、一枚構成の旧add呼び出しはコピー手順を表示するだけにする。

## 依存ライブラリ

生成するCargo.tomlは[AtCoderのRust 1.89.0の一覧](https://img.atcoder.jp/file/language-update/2025-10/language-list.html)にあるライブラリを固定バージョンで宣言する。superslice、ac-library-rs、itertoolsなどを毎回足す必要はない。全依存の初回ビルドには時間がかかるため、事前にテンプレート検証を実行してキャッシュを作る。

ローカルrustcと提出先rustcのバージョンが違う場合、新しい標準APIが提出先にない可能性は残る。既存のグローバルtoolchainを自動変更・インストールはしない。

## 環境側の回帰テスト

問題を解く際は不要。テンプレート・ツールを変更した後の開発者向け検証。

```sh
cargo test --offline -p ahc-cli
python3 -m unittest discover -s tests -p 'test_*.py'
python3 scripts/check-templates.py
python3 scripts/check-workflow.py
```

後半二つは `.tools/` に隔離したコピーを生成し、実際のコンテストのソースや記録を書き換えない。検証用ディレクトリは調査のため残す。依存がキャッシュにない端末ではoffline実行に失敗するので、通信可能な事前準備時に依存取得が必要。

`check-templates.py` は intro に加えて AHC071 と AHC073 の練習環境も作る。seed 0、1 を公式ツールで採点し、貪欲と幅1の一致、通常ビームと差分ビームの一致、元のソースが変わらないことを検証する。

debugでは候補の採否に関係なく `debug_validate` を呼ぶ。問題固有の検算を書かなければ何も検出できない。重い検算ではdebugが遅くなるため、時間評価はrelease、正しさの確認は小さい入力・固定反復で分ける。

本番利用前には、更新したテンプレートが実際に事前公開され、提出コードのURLがその内容を参照することを別途確認する。ローカルでの修正・検証成功だけでは公開済みにならない。
