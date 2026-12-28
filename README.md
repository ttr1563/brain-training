# noutore

日々の作業の合間に、ターミナルで自分の頭を使って考える練習ができます。通信は不要です。

[ブラウザで3問遊ぶ](https://ttr1563.github.io/brain-training/) ・ [インストール方法](https://ttr1563.github.io/brain-training/#install)

## ダウンロード

[紹介ページ](https://ttr1563.github.io/brain-training/#install)でOSとCPUを選ぶと、ビルド済み版のダウンロードと、ハッシュを検証してインストールするコマンドを利用できます。Rustは不要です。

[GitHub Releases](https://github.com/ttr1563/brain-training/releases)から直接取得する場合は、同じリリースの `SHA256SUMS` と照合し、展開したフォルダーで次のコマンドを実行してください。

| PC | ファイル | 起動 |
| --- | --- | --- |
| Mac（Apple Silicon） | `noutore-macos-arm64.tar.gz` | `./noutore` |
| Mac（Intel） | `noutore-macos-x64.tar.gz` | `./noutore` |
| Windows x64 | `noutore-windows-x64.zip` | `.\noutore.exe` |
| Linux x64 | `noutore-linux-x64.tar.gz` | `./noutore` |
| Linux ARM64 | `noutore-linux-arm64.tar.gz` | `./noutore` |

LinuxはUbuntu 22.04相当のglibc環境向けです。macOSの公証やWindowsのコード署名は行っていません。OSの保護で起動できない場合はソースからのビルドも選べます。

## 使い方

```console
noutore
noutore quick
noutore daily
noutore calc --time 60
noutore calc --endless
noutore calc 5
noutore deep
noutore weak
noutore stats
noutore --help
```

対話端末では ↑ ↓ で選び、Enter で開始します。番号や名前でも選べます。回答は Enter で確定します。Esc で終了し、元の端末画面に戻ります。練習中の表示は端末の通常画面に残りません。成績は stats で確認できます。

## 連続計算

メニューの先頭から60秒、3分、無制限を選べます。noutore calc --time 90 のように秒数を 1〜86400 で指定できます。noutore calc --endless は無制限です。どちらも対話端末で使えます。

Enter を押すと次の式に切り替わり、正解は GOOD、連続正解は COMBO、誤答は赤い MISS で表示します。演出中も次の答えを入力できます。時間切れ、Esc または q で今回の結果を表示し、Enter で閉じます。未確定の回答は採点しません。Ctrl+C は結果画面を開かずに終了します。

時間指定では残り半分でタイマーが黄色に、残り20%で赤に変わり、画面の広さに合わせて数字が大きくなります。連続計算中に `M` を押すと、その回の拡大とアニメーションをオン・オフできます。

## 通常の練習

quick は計算・仲間外れ・数列の３問、daily は日付に応じた５問、weak は成績が低い分野から３問です。個別の分野では問題数を 1〜100 で指定できます。省略すると１問です。

- calc は四則演算です。表示前に式を登録します。どのコースでも、途中終了や不正解を含め同じ履歴内で同じ式は出しません。加算・乗算は左右を区別しません。候補を使い切ると数字の範囲が広がります。
- memory は数字をそのまま、reverse は逆順で入力します。nback は最後の数字と指定された個数だけ前の数字を比べます。表示が消えてから入力します。
- focus は仲間外れの行、logic は鶴亀算、pattern は数列の続き、code は JavaScript の出力を答えます。
- words は連想、estimate は概算、deep は仮説・根拠・反例・結論を言葉にします。これらは自己評価です。問題は questions/prompts.json で追加できます。計算以外では同じ問題が出ることがあります。

自動採点では同じ難易度で３問連続正解すると１段階上がり、３問連続不正解で１段階下がります。範囲は１〜５です。回答で５ XP、正解または自己評価１でさらに５ XP を得ます。100 XP ごとにレベルが上がります。成績はゲーム内の指標です。

## データの保存

旧コマンド `brain` と同じ保存先を使うため、成績と計算の出題履歴をそのまま引き継げます。

Linux・macOSでは `~/.local/share/brain/brain.db`、Windowsでは `%LOCALAPPDATA%\noutore\brain.db` へ式・実施日・分野・成否・難易度・所要時間を保存します。自由回答の内容は保存しません。日付はホストの現地時刻に従います。履歴を移す場合は全ての noutore を終了してからこのファイルをコピーしてください。履歴を失うと以前の式も再び出題されます。

## ビルドとインストール

Linux で Rust 1.91 以降と C コンパイラを用意し、リポジトリのルートで実行します。

```console
cargo test --locked
cargo install --locked --path .
noutore
```

Cargo のインストール先を PATH に追加してください。問題はビルド時に組み込まれます。実行ファイルの隣に `questions/prompts.json` を置くと、再ビルドせずに自由回答の問題を差し替えられます。

## 開発への参加

変更は [プルリクエストのルール](CONTRIBUTING.md) に沿って提出してください。
