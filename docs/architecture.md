# 構成と境界

`ahc-rust` は競技・ローカル採点、別repoの `ahc-studio` は配信を担当する。各contestは独立したCargo workspaceで、Cargo.lockとtargetを閉じ込める。配信環境は確定したresults/latest.jsonを読み、競技コードを変更・起動しない。

## ソースの正本

生成元は `templates/contest/src` の入出力・State・構築エンジンと、`templates/framework`・`templates/states`・`templates/snippets`・`templates/solvers` に分けて管理する。

newはincludeを再帰展開し、コンテストには次を生成する。

- `src/bin/a.rs`: 型付き入出力、ConstructiveState、貪欲、mainが入る一枚。
- `samples/*.rs`: ビームは `beam.sh` が読み込む。乱択や局所探索は複製先に貼る。
- `samples/complete/*.rs`: introの入出力とStateまで含む動く完成例。

生成後の正本はコンテスト内の各bin。build/run/exportで元テンプレートから再生成せず、手元の探索関数も自由に編集する。テンプレート更新は既存の解法へ自動反映しない。

## 探索と状態

ConstructiveStateは貪欲・乱択・ビームで共用する。入力全体をcloneせず、各メソッドへ&Inputを渡す。初期版は状態を複製して候補を評価する。軽量評価を実装し、重複排除を使わない場合は、順位を決めた後の採用候補だけを複製する。通常ビームと履歴版は選ばれた完成解のうち最良の1件を保管し、未完成の候補だけを次の層で展開する。差分版は固定深さで、状態を1つ持ち、進む操作と戻す操作を繰り返す。

局所探索は完成解に対する別StateとMoveを持つ。directは出力を直接変更、rebuildはパラメータから出力と評価をまとめて再構築する。どちらもintroで実際に変化する近傍を実装し、apply/undo・キャッシュ・再構築の整合を検算する。

## 実行の入口

公開する日常コマンドはscriptsに統一する。ahc-cliはスクリプトの実装と外部連携用の互換入口として残す。旧addは新しい一枚構成のコピー手順を表示し、既存ソースを変更しない。古い分割APIへ新しいサンプルの一部分だけを注入しない。

共通libの実体はABC側一つ。referencesはその検索用リンク。solverが必要とするコードはcontestへコピーする。
