# Listening Atlas Next

Spotify のデータ開示 ZIP を自分のコンピューターで読むためのデスクトップアプリです。音源を取得したり再生したりする機能はありません。既存版から独立した新規プロジェクトで、旧版のデータ・設定・プログラムを参照しません。

## はじめに

1. 「プロフィール」を作成します。家族や別アカウントは別々のプロフィールにしてください。
2. Spotify から受け取った **アカウントデータ / 技術ログ / 拡張ストリーミング履歴** の ZIP を、解凍・再圧縮せずに選択します。一度に最大3個選べます。元のZIPは変更しません。
3. 概要から期間、曲・アーティスト、ライブラリー、技術記録、発掘を切り替えます。公式 Wrapped と本アプリの集計は別の表示です。測定値がないことはゼロを意味しません。
4. Spotifyで開けるのは有効な曲IDのある項目だけです。明示的に選んだときのみ既定ブラウザーで公式曲ページを開きます。ブラウザー側のSpotifyログインや通信はアプリの外です。

同じ種類のZIPを同じプロフィールにもう一度追加することはできません。別の種類は後から追加できます。Spotifyから新しく取り寄せた一式を比較し直すときは新しいプロフィールを作ってください。ローカルの印は別プロフィールへ引き継がれません。

### 保存先と削除

プロフィールごとにローカルSQLiteを分けて保存します。アプリ独自のアップロード・テレメトリー・アートワーク取得・自動更新はありません。OSのアカウントにアクセスできる人はファイルを読めるため、これは暗号化保管庫ではありません。アプリを終了してデータディレクトリをバックアップできます（使用中のSQLiteファイルを単独でコピーしないでください）。

- Windows: `%LOCALAPPDATA%\local.listeningatlas.next`
- macOS: `~/Library/Application Support/local.listeningatlas.next`
- Linux: `${XDG_DATA_HOME:-~/.local/share}/local.listeningatlas.next`

書き込み可能な場所で実行ファイルに `--portable` を付けて起動すると、プロフィールDBのみ実行ファイルの隣の `ListeningAtlasNext.Data/` に分離できます。通常のプロフィールとは混ざりません。WebViewのキャッシュとテーマなどの表示設定はOS側のWebView領域に残る場合があります。

全プロフィールを消すには、アプリ終了後、このアプリ専用ディレクトリだけを削除します。Spotifyからもらった元ZIPと既存版には影響しません。

## ビルド

[Tauri 2のOS別前提](https://v2.tauri.app/start/prerequisites/)に従い、Rust stable（このプロジェクトの固定版）、Node 24、pnpm 11.25.0 を準備します。Windows は MSVC C++ x64 と Windows SDK、WebView2 Runtime、macOS は Xcode Command Line Tools、Linux は WebKitGTK 4.1 などが必要です。

```sh
pnpm install --frozen-lockfile
pnpm run check
pnpm run build
cargo test --manifest-path src-tauri/Cargo.toml --locked
pnpm exec tauri build --no-bundle -- --locked
```

実行ファイルは `src-tauri/target/release/listening-atlas-next`（Windowsでは `.exe`）です。開発起動は `pnpm exec tauri dev`。Windowsの実行にはWebView2が必要です。成果物を公開するときはソースと合成テストだけを対象とし、実データZIPやプロフィールDBは含めません。

## 構成

Svelte 5 + TypeScript / Vite によるUI、EChartsのグラフ、Tauri 2の限られたIPCを通したRust + SQLiteの処理で構成しています。フロントにはファイルシステム・シェルへの汎用権限を与えていません。ZIPはOSの選択ダイアログで選んだものだけをRust側で読みます。