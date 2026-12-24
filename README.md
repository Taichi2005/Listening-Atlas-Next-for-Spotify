![Listening Atlas Next。聴取履歴を地図のようにたどる、ミント色の等高線の表紙](docs/atlas-cover.svg)

# Listening Atlas Next

**あの頃、何をよく聴いていた？** Spotifyから受け取ったデータを開くと、月ごとの再生時間から当時のランキングや一曲ずつの履歴まで、自分のパソコンでたどれます。アプリへのSpotifyアカウント連携やAPIキーの設定は不要です。

**[デスクトップ版をダウンロード →](https://github.com/Taichi2005/Listening-Atlas-Next/releases)**　·　[初回の取り込み](#初回の取り込み)　·　[画面ガイド](#画面ガイド)　·　[ジャケット画像](#ジャケットを表示する)

## ダウンロード

[Releases](https://github.com/Taichi2005/Listening-Atlas-Next/releases) で使いたいプレビューの **Assets** を開き、OSに合うZIPを選んでください。**Source code** は開発用で、アプリは入っていません。

| お使いの環境 | ZIP名の末尾 | 展開したら |
| --- | --- | --- |
| **Windows · x64** | `Windows-x64.zip` | フォルダーごと展開し、`Listening Atlas Next.exe` を起動。WebView2 Runtimeが必要です。 |
| **macOS · Apple Silicon** | `macOS-arm64.zip` | 展開した `.app` を「アプリケーション」へ。Intel Mac用ではありません。最小OSは各リリースを参照してください（Preview 1のバイナリ指定はmacOS 11）。 |
| **Ubuntu 24.04 · x64** | `Linux-x64.zip` | 展開した `.deb` をパッケージインストーラーで開きます。GTK 3・WebKitGTK 4.1が必要です。 |

Windowsはコード署名なし、macOSはad-hoc署名のみ（Developer ID署名・公証なし）、Linuxのパッケージは署名なしです。**OSの保護を無効にせず**、起動できない場合は各リリースの確認範囲を参照してください。macOS・Linuxのビルド検証と実機でのGUI起動確認は別で、後者は未確認です。

<details>
<summary>ダウンロードしたZIPを照合する</summary>

同じリリースの、ZIPと同名の `.sha256` を開きます。WindowsはPowerShellの `Get-FileHash -Algorithm SHA256 "ZIPのファイル名"`、macOSは `shasum -a 256 "ZIPのファイル名"`、Linuxは `sha256sum "ZIPのファイル名"` で得た64桁と照合してください。一致しないファイルは起動しないでください。照合は破損や取り違えの確認用で、開発者署名の代わりではありません。

</details>

## 初回の取り込み

1. **Spotifyに欲しいデータを申請。** [アカウントのプライバシー設定](https://www.spotify.com/account/privacy/) の「お客様のデータのダウンロード」から選びます。準備には**数日から数週間**かかることがあります。すでにZIPを持っていれば次へ。
2. **Nextで「プロファイルを作成」。** アプリ内だけで使う名前を付けます。家族や別アカウントの履歴は別のプロファイルへ。
3. **「ZIPを取り込む」を選択。** Spotifyから届いたZIPを**解凍せずに**選びます。一度に最大3つ。1種類だけでも始められます。元のZIPは変更しません。

| 見たいもの | Spotifyに申請するデータ |
| --- | --- |
| 数年ぶんの変化、以前よく聴いていた曲 | **拡張ストリーミング履歴**。通常の再生履歴より長い期間を調べたい場合はこちら。表示できるのは提供された記録の範囲です。 |
| 保存曲、プレイリスト、通常の再生履歴 | **アカウントデータ**。年ごとの振り返りも、公式サマリーが提供されていればここから確認できます。 |
| ファイル選択時のビットレート、接続・出力経路 | **技術ログ情報**。記録される項目は利用環境により異なります。 |

別の種類は後から追加できます。同じ種類を取り直したときは、重複を避けるため**新しいプロファイル**に取り込んでください。長期履歴があれば再生の主集計にはそちらを使い、通常履歴と足し合わせません。[Spotify公式：データに含まれる項目](https://support.spotify.com/jp/article/understanding-your-data/)

## 画面ガイド

![ライトテーマの概要。期間の切り替え、再生時間・回数・日数、月ごとのグラフが上から順に並ぶ](docs/demo-overview.png)

*画面写真はUIテスト用のモックによるレイアウト例です。曲名・名義・画像・数値はすべて架空で、集計カードの項目は実際のデータ表示と異なる場合があります。*

| 画面 | こんなときに |
| --- | --- |
| **概要** | いつよく聴いていたか、期間を切り替えて月別のグラフで見渡す。 |
| **ランキング** | 再生時間と回数を見比べ、「長く聴いた曲」と「何度も戻った曲」の違いを探す。 |
| **再生履歴** | 日付や曲名で当時の記録を探す。表示時刻は日本時間（JST）。 |
| **ライブラリ** | 保存してある曲を確認する。保存しただけの曲は再生回数に含まれない。 |
| **プレイリスト** | リストを選んで収録曲を順番に見る。 |
| **年ごとの振り返り** | 取り込んだ公式Wrappedの項目を年別に見る。Nextが計算したランキングとは別。 |
| **発掘** | 保存・リスト・推薦ログにあるが再生記録に見当たらない曲や、しばらく聴いていない曲を、候補の理由と一緒に見る。 |
| **技術データ** | ビットレートなどの記録を母数・観測数と一緒に見る。設定値は聴感上の音質や実測通信速度ではない。 |

<details>
<summary>画面例：発掘で候補の理由を見る</summary>

![ダークテーマの発掘。架空の候補ごとに図形のサムネイル、出所やルール点、選んだ根拠を表示](docs/demo-discovery.png)

「未記録」は、取り込んだ記録に一致する再生が見つからないという意味です。一度も聴いたことのない曲とは限りません。気になった曲に付けた印はそのプロファイル内だけに保存されます。

</details>

<details>
<summary>画面例：技術データで観測数と母数を読む</summary>

![ダークテーマの技術データ。架空の指標の平均、観測数12、母数15、単位を並べた例](docs/demo-technical.png)

この例の平均は15件すべての値ではなく、測定値がある12件についての値です。記録されなかった値をゼロとして補いません。

</details>

## ジャケットを表示する

**Preview 2では画像を一枚ずつ用意する必要はありません。** 初期状態はオフです。使いたいプロファイルで **「オンラインのジャケット画像を表示」** を選ぶと、表示中のアルバムを自動で照合します。手動で設定した画像があればそちらを優先します。

![「画像の詳細」で代表ジャケットと出典を確認する画面。オンライン画像の代わりに架空の幾何学模様を使用](docs/demo-artwork.png)

*画面例の図形はテスト用に描いたもので、外部から取得したジャケットではありません。*

- **照合先：** [MusicBrainz](https://musicbrainz.org/) に、その画面で必要な**アーティスト名とアルバム名**を送ります。一致した作品グループのIDを使い、[Cover Art Archive](https://musicbrainz.org/doc/Cover_Art_Archive)・配信先のInternet Archiveから画像を取得します。通信先には通常の通信と同様にIPアドレスも伝わります。
- **送らないもの：** 元ZIP、プロファイル名、SpotifyのID・認証情報、再生日時・回数、全履歴、手動で選んだ画像。全ライブラリの一括照合はしません。同じ盤はまとめて、表示ページにつき最大8件を順に処理します。MusicBrainzへの問い合わせは1秒に1件以下です。
- **出典と限界：** 項目の「出典」からMusicBrainzの該当作品を開けます。画像は作品を代表する一枚で、聴いた国・版・再発盤のジャケットと一致する保証はありません。候補が複数ある、未発見、通信失敗などの場合は既定アイコンのままです。取得に失敗したときは「再試行」を使えます。
- **保存と停止：** 自動取得画像のキャッシュはメモリ内のみで、有効期間は30分です。「オフにする」で自動取得を止め、そのプロファイルの自動画像キャッシュを消します。手動画像は残ります。画像の権利は各権利者に帰属し、表示できることは転載の許可を意味しません。

<details>
<summary>補助機能：自分の画像を使う・差し替える・解除する</summary>

曲やアルバムのサムネイルを押し、「画像の詳細」→「補助設定 · 手動画像を管理」→「画像を選ぶ」。**曲個別**の画像は、**同じ名義・盤名で共有**した画像より優先されます。同名の別盤を分けたいときは曲個別を、アルバムIDが分かる項目では「アルバム固有」を使えます。識別情報が足りない項目には設定できません。

PNG・JPEG・WebPの静止画に対応（8 MiB以下、各辺6,000 px以下、1,200万画素以下）。縦横比を保った長辺最大360 pxのPNGを、そのプロファイルのDBに保存します。元ファイル・ファイル名・パス・EXIF情報は保存しません。手動画像は外部に送信しません。

「画像を解除」で消すのはアプリ内の設定です。元ファイルは変更しません。DBの空き領域や作成済みのバックアップからの完全消去を保証する操作ではありません。

</details>

## プライバシーと保存先

聴取履歴の集計・検索は端末内で完結し、オンライン画像の照合とは別です。公開ソース・配布版・このページには、利用者のSpotify ZIP、プロファイルDB、個人のランキングや画像、APIから取得した実際のジャケットを含めません。テレメトリーやアプリ独自の自動更新もありません。有効な曲IDがある項目で自分で「Spotify」を選ぶと、公式曲ページを既定ブラウザーで開きます。アプリ内での再生はありません。

<details>
<summary>保存先・バックアップ・削除・ポータブル起動</summary>

| OS | 標準のデータフォルダー |
| --- | --- |
| Windows | `%LOCALAPPDATA%\local.listeningatlas.next` |
| macOS | `~/Library/Application Support/local.listeningatlas.next` |
| Linux | `${XDG_DATA_HOME:-~/.local/share}/local.listeningatlas.next` |

プロファイルごとにSQLiteデータベースを分けます。暗号化保管庫ではないので、共有PCではOSのユーザーアカウントも分けてください。バックアップはアプリを終了し、上のフォルダー全体をコピーします。使っている最中のDBだけをコピーしないでください。

書き込み可能な場所の実行ファイルに `--portable` を付けると、プロファイルのデータを実行ファイルの隣の `ListeningAtlasNext.Data/` に保存します。WebViewのキャッシュや表示設定はOS側に残る場合があります。全プロファイルを消すには終了後、**該当するNext専用データフォルダーだけ**を削除します。元ZIPには影響しません。

</details>

<details>
<summary>開発環境・ビルド・CI</summary>

画面は **Svelte 5 / TypeScript / Vite**、グラフは **Apache ECharts**、デスクトップ部分は **Tauri 2 / Rust**、保存先は **SQLite** です。ファイル選択や集計はRust側が担当します。

[OS別のTauri前提環境](https://v2.tauri.app/start/prerequisites/) と [固定のRustツールチェーン](rust-toolchain.toml)、Node.js 24、pnpm 11.25.0を用意し、リポジトリのルートで実行します。

```sh
pnpm install --frozen-lockfile
pnpm run check
pnpm run build
cargo test --manifest-path src-tauri/Cargo.toml --locked
pnpm exec tauri dev
```

リリース用のビルドは各OSで `node scripts/native-build.mjs portable`（Windows）、`node scripts/native-build.mjs app`（macOS）、`node scripts/native-build.mjs deb`（Linux）。[CIの定義](.github/workflows/native-preview.yml) と [実行履歴](https://github.com/Taichi2005/Listening-Atlas-Next/actions/workflows/native-preview.yml) で、3環境のビルドと匿名の合成データを使った検証範囲を確認できます。CI通過は実機GUI・署名・公証の保証ではありません。

</details>

<details>
<summary>ライセンス・既知の制約・不具合報告</summary>

- Nextは旧Listening Atlasと独立した新規プロジェクトです。旧版のプログラムや設定を参照せず、旧版への上書きやデータ移行は不要です。Spotifyの公式アプリではありません。
- 使用ライブラリごとのライセンス通知は各配布ZIPの `THIRD_PARTY_NOTICES.txt` に同梱しています。この通知はNext本体の再利用条件を定めるものではありません。
- 振り返り・発掘・技術データは、エクスポートに該当する記録がなければ表示できません。欠測はゼロや低評価とは区別します。
- [不具合を報告する](https://github.com/Taichi2005/Listening-Atlas-Next/issues) ときは、OS、アプリの版、操作手順を添えてください。**個人のZIP、DB、ログ原文、履歴や名前が写った画像は添付しないでください。**

</details>

[配布版と変更履歴](https://github.com/Taichi2005/Listening-Atlas-Next/releases)　·　[画像付きREADMEをGitHubで読む](https://github.com/Taichi2005/Listening-Atlas-Next#readme)
