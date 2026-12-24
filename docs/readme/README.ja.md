![Listening Atlas Next。聴取履歴を地図のようにたどる、ミント色の等高線の表紙](../atlas-cover.svg)

# Listening Atlas Next

[English](../../README.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [한국어](README.ko.md)

**あの頃、何をよく聴いていた？** Spotifyから受け取ったデータを、自分のパソコンだけで使える音楽のアーカイブに。日々の聴取時間、何度も戻った曲、一つひとつの再生記録をたどれます。アプリへのSpotifyアカウント連携やAPIキーの設定は不要です。

`v0.5.0 · Preview 7` · `5言語対応` · `Windows / macOS / Linux`

**[Preview 7をダウンロード →](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/tag/atlas-next-v0.5.0-preview.7)** · [すべてのリリース](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases) · [はじめに](#はじめに) · [画面ガイド](#画面ガイド) · [プライバシー](#プライバシーと保存先)

![匿名の5言語テスト用プロファイルによる日本語の概要画面](../demo-language-ja.png)

*掲載する画面写真はすべて架空のデータと自作のテスト用画像によるものです。利用者のSpotify履歴や外部サービスから取得した実際のジャケットは含みません。*

## ダウンロード

OSに合うZIPを選んでください。GitHubの **Source code** は開発用で、アプリは入っていません。

| お使いの環境 | Preview 7の配布ファイル | 展開後の操作 |
| --- | --- | --- |
| **Windows · x64** | [Windows ZIP](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.5.0-preview.7/Listening-Atlas-Next-0.5.0-Windows-x64.zip) · [Windows SHA-256](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.5.0-preview.7/Listening-Atlas-Next-0.5.0-Windows-x64.zip.sha256) | `Listening Atlas Next.exe` を起動（WebView2 Runtimeが必要）。 |
| **macOS · Apple Silicon** | [macOS ZIP](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.5.0-preview.7/Listening-Atlas-Next-0.5.0-macOS-arm64.zip) · [macOS SHA-256](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.5.0-preview.7/Listening-Atlas-Next-0.5.0-macOS-arm64.zip.sha256) | `.app` を「アプリケーション」へ。Intel Mac用ではありません。バイナリが指定する最小OSはmacOS 11.0です。 |
| **Ubuntu 24.04 · x64** | [Linux ZIP](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.5.0-preview.7/Listening-Atlas-Next-0.5.0-Linux-x64.zip) · [Linux SHA-256](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.5.0-preview.7/Listening-Atlas-Next-0.5.0-Linux-x64.zip.sha256) | `.deb` をパッケージインストーラーで開きます（glibc 2.39、GTK 3、WebKitGTK 4.1が必要）。 |

詳細な検証範囲とOS要件は [リリースノート](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/tag/atlas-next-v0.5.0-preview.7) をご覧ください。

> [!IMPORTANT]
> プレビュー版です。WindowsとLinuxは未署名、macOSはad-hoc署名のみ（Developer ID署名・公証なし）です。Windowsでは実機GUIを確認済みですが、macOS・Linuxの物理デスクトップ上のGUI起動は未確認です。Preview 7のLinux CIではXvfb仮想画面上で25秒の匿名起動と空プロファイルのSQLite `quick_check` を確認していますが、物理デスクトップでの検証ではありません。**OSの保護を無効にしないでください。**

<details>
<summary>ダウンロードしたZIPを照合する</summary>

同じリリースのZIPと同名の `.zip.sha256` を開き、以下のコマンドで得た64桁のSHA-256と照合します。

| OS | コマンド |
| --- | --- |
| Windows（PowerShell） | `Get-FileHash -Algorithm SHA256 "filename.zip"` |
| macOS | `shasum -a 256 "filename.zip"` |
| Linux | `sha256sum "filename.zip"` |

一致しないファイルは起動しないでください。照合は破損や取り違えを検出するためのもので、開発者署名の代わりではありません。

</details>

## はじめに

1. **Spotifyにデータを申請。** [アカウントのプライバシー設定](https://www.spotify.com/account/privacy/) から必要な種類を選びます。準備には**数日から数週間**かかる場合があります。
2. **「プロファイルを作成」。** アプリ内で使う名前を付けます。家族や別アカウントのデータは別のプロファイルへ。
3. **「ZIPを取り込む」。** Spotifyから届いたZIPを解凍せずに選びます。一度に最大3つ、1種類だけでも始められます。元のZIPは変更しません。

| 見たいもの | Spotifyに申請するデータ |
| --- | --- |
| 数年ぶんの傾向、以前よく聴いていた曲 | **拡張ストリーミング履歴**。表示できるのはSpotifyから提供された記録の範囲です。 |
| 保存曲、プレイリスト、通常の再生履歴 | **アカウントデータ**。公式年次サマリーが提供されていれば確認できます。 |
| 選択ファイルのビットレート、接続・出力経路 | **技術ログ情報**。記録される項目は利用環境によって異なります。 |

別の種類は後から追加できます。一般のZIP取り込みでは同じ種類の追加を拒否します。エクスポート一式を取り直したら新しいプロファイルを使ってください。0.4以降は既存プロファイルの公式Wrapped・技術指標だけを明示的に更新できます。拡張履歴がある場合は聴取の主履歴として使用し、通常履歴と足し合わせません。

[Spotify公式：データに含まれる項目](https://support.spotify.com/jp/article/understanding-your-data/)

<details>
<summary>既存プロファイルを更新する（聴取履歴を置き換えない）</summary>

同じアカウントの元資料であることを自分で確認し、先にデータフォルダーをバックアップしてください。NextはZIPからアカウント所有者を自動照合しません。

- **年ごとの振り返り：** 「公式Wrappedを追加・更新」でAccount ZIPまたは単独の `WrappedYYYY.json` を選びます。資料に含まれる年の公式行だけを入れ替えます。別年、再生履歴、本人補足、マーク、画像は保持します。公式データが提供されていない年も本人補足・独自集計とは区別します。
- **技術データ：** 以前取り込んだ同じTechnical ZIPで「同じ技術ZIPで指標を更新」を選ぶと、新たに対応した端末OS、回線別取得量、所要時間などを追加できます。元の正規化済み技術観測（イベントの順序・重複を含む）と推薦記録（全件・重複）を照合し、一致しない資料は拒否します。ZIPバイト全体の同一性や所有者の確認を証明するものではありません。元のイベントID、既存の記録、他の資料は維持します。
- どちらの更新もトランザクションで処理します。確定前に失敗・取消された場合は既存データを変更しません。元ZIPも書き換えません。

</details>

### 表示言語

アプリ内で **日本語・English・简体中文・繁體中文・한국어** を選べます。初期設定は日本語。「システム（自動）」では環境の言語を参照し、対応外なら日本語になります。画面を切り替えるだけで設定は保存されます。

曲名、名義、アルバム名、プレイリスト名、本人補足、Spotifyが提供した原文の値は翻訳しません。記録日時の集計境界（JST）、再生時間・回数・順位、画像取得への同意、保存済みプロファイルも変わりません。WebViewが設定を読み込む前の重複起動・保存先警告は5言語をまとめて表示します。OS標準のファイル選択や日付入力カレンダーは環境の言語に従う場合があります。

[言語ガイド](../languages.md)

<details>
<summary>5言語の画面を比較する</summary>

Windows上の同じ架空プロファイルで、集計条件を変えずに表示言語だけを切り替えた実画面です。

| 日本語 | English |
| --- | --- |
| ![日本語の概要](../demo-language-ja.png) | ![English overview](../demo-language-en.png) |
| **简体中文** | **繁體中文** |
| ![简体中文概览](../demo-language-zh-cn.png) | ![繁體中文概覽](../demo-language-zh-tw.png) |
| **한국어** | |
| ![한국어 개요](../demo-language-ko.png) | |

</details>

## 画面ガイド

Preview 7（0.5.0）では5言語のUI、日付・数値・集計ラベル、進捗・エラー、ネイティブのファイル選択が対応しました。以前のNextで追加した作品・個別記録の詳細、年次の公式・独自集計の分離、技術グラフ、時系列の拡大も引き続き利用できます。

| 画面 | こんなときに |
| --- | --- |
| **概要** | 月・週・日グラフ、選択範囲の上位曲・名義、資料別の収録範囲を見る。 |
| **ランキング** | 再生時間、正の再生記録、30秒以上、再聴日数、保存状態を比較して聴取詳細を開く。 |
| **再生履歴** | 日付・曲名で記録を探し、曲の集計と個々のイベントの出典・状態・理由を分けて見る。時刻はJST。 |
| **ライブラリ** | 保存してある曲を探す。保存しただけの曲は再生回数に含まれない。 |
| **プレイリスト** | 記録されたリストの曲を収録順に確認。 |
| **年ごとの振り返り** | 公式Wrapped、本人補足、Nextの暦年別集計を混ぜずに見る。 |
| **発掘** | 保存・リスト・推薦ログにあるが再生記録に見当たらない曲、もう一度聴きたい曲を根拠と一緒に見る。 |
| **技術データ** | ビットレート・取得量・出力経路などを、単位・観測数・対象数・欠測と比較する。 |

<details>
<summary>概要のダッシュボード</summary>

![匿名データによる0.4の概要。集計、上位曲、資料別範囲、全域レール](../demo-dashboard.png)

</details>

### 数年から、気になる一日まで

![上は全期間の月別グラフ、下は2024年2月の拡大例。全域レールの月別の推移は残る](../demo-overview.png)

*0.3で追加した拡大例。現在の版でも使えます。*

「30日」「90日」は今日基準。古いエクスポートを見るには **「末尾30日」「末尾90日」** を使い、記録の最終日を基準に表示できます。

1. 概要の **全域レール（月別）** の両端をドラッグします。選択範囲の移動やCtrl＋ホイールでも調整できます。
2. 月・週の棒またはラベルを選ぶと、現在のズーム範囲と日付条件が重なる日を日別に表示します。
3. キーボードでは日付・「粒度」を指定し **「範囲を表示」**。月・週の選択欄や詳細表の「日別へ」でも掘り下げられます。
4. **「前の範囲へ」** で一つ前に戻り、**「全域に戻す」** で現在の日付・種別条件の全域へ戻ります。

自動粒度では日別（62日以下）・週別（63～126日、月曜始まり）・月別（127日以上）に切り替わります。JSTで集計し、日付をまたいだ再生を日割りで推定しません。実測0ms、記録なし、観測範囲外、時間不明は別々の状態です。欠測を0で補わず、一部時間不明の期間は判明分だけを合計します。

### 聴取詳細

履歴やランキングから曲・名義・アルバム・個々の再生イベントの詳細を開けます。初回と最終、選択期間と全記録期間、時間・正の再生記録・30秒以上・異なる再生日、根拠の資料、保存・プレイリストの状態、月や年の変化を確認できます。

曲URIがある場合はそのIDで識別します。IDがない場合の厳密な曲名・名義・盤名の一致は同一録音の証明ではありません。個別再生イベントの詳細も曲集計とは別です。Spotifyの有効な曲・アーティスト・アルバムIDがある項目だけでボタンを表示し、選んだときのみ既定のブラウザーで公式ページを開きます。再生機能はありません。

<details>
<summary>作品と記録の聴取詳細</summary>

![匿名の曲詳細。記録期間、回数、資料、保存、プレイリスト、URI](../demo-detail.png)

</details>

### 年ごとの振り返り

年度選択の下から **公式Wrapped・履歴集計・本人補足** へ直接移動できます。3つは明確に分けます。

- **公式Wrapped：** Spotifyが提供した順位・数値をそのまま表示。公式の期間や基準は暦年集計と異なる場合があります（[2025 Wrappedの集計基準](https://newsroom.spotify.com/2025-12-03/how-your-wrapped-is-made/)）。名称がなければ不明のまま、順位・ID・値があれば残します。
- **履歴集計：** 取り込んだ主履歴を使ったNextの暦年統計。
- **本人補足：** ローカルのプロファイルで自分の確認した内容を記録・修正・解除できます。公式データがない年も利用可能。公式順位・値を書き換えません。公式順位への紐付けには識別子の一致が必要です。

<details>
<summary>提供名称・公式識別子の扱い</summary>

- 同一URIと一意に取込済み名称が照合できた場合だけ表示します。一つのURIに複数の名称がある場合は不明として、順位・ID・聴取詳細を残します。
- Daylistの概念語は同年・同一概念ID・一意の対応だけを**参考候補**として示します。公式ジャンル名ではありません。
- 2025 Club・Roleのコードは、[Spotify公式Wrappedハブ](https://newsroom.spotify.com/2025-wrapped/) と [公式Club説明](https://newsroom.spotify.com/2025-12-03/wrapped-clubs-overview/) に掲載の名称辞書と一致する場合だけ説明。未確認コードや他の年への推定はしません。
- 公式資料にない項目やスクリーンショットから本人が記録した覚え書きは、公式値扱いしません。

![架空の2025年画面。独自暦年集計、公式記録、本人補足を分離](../demo-year.png)

</details>

### 発掘

「未記録候補」は、取り込んだ記録に一致する再生がないという意味です。一度も聴いたことがない曲とは限りません。候補につけた印はプロファイル内だけに保存します。

<details>
<summary>候補と理由の画面例</summary>

![匿名のダークテーマ発掘。HTTP429の停止中も手動・取得済み画像を維持](../demo-discovery.png)

*0.2.1の匿名モック例です。実動作の待機時間は最低60秒で、サービスと原因に応じます（テストは短縮）。*

</details>

### 技術データ

| 比較する記録 | 単位と読み方 |
| --- | --- |
| ファイル選択とWi-Fi・モバイル設定 | 選択値・希望値などを **kbps** で比較。聴感上の音質の測定値ではありません。 |
| データ取得量 | Downloadイベントの経路別・回線別の **MiB**（1 MiB = 1,048,576 B）。別の分類軸で、全通信量や実効速度を推計しません。 |
| 出力・端末・接続 | 出力経路の報告区間、主履歴の端末種別、接続方式、機器間転送結果をそれぞれの記録件数で表示。 |
| 遅延・エラー | 所要時間 **ms** と、途切れ・再試行・エラー・重大フラグなどの報告件数。原因は推定しません。 |

構成比グラフは対象イベント数と未記録を含めた全内訳で100%を表します。希望値と選択値、OS・経路などは同一イベント内で根拠を確認できる場合のみ比較します。古いプロファイルでは新指標が欠測となる場合があり、技術ZIPの限定更新で追加できます。

**「時間推移」「遅延・エラー」** の技術粒度は日別・週別・月別（JST、月曜始まり）。時系列は最大で直近200期間を表示し、日付条件を反映します。明細の検索・ページ切替はグラフに影響しません。実測0は0、母数そのものがない期間は空白。構成比の欠測は未記録区分として母数に含めます。**「グラフの数値・観測母数」** で値、観測数、対象数、欠測、最小・最大を確認できます（必要なら表を横スクロール）。

イベントを根拠なしに同じ再生に結びつけず、設定値から聴感上の音質・実効速度・エラー原因を推定しません。

<details>
<summary>構成比グラフと観測母数の画面例</summary>

![匿名の選択ファイルビットレートの週別構成比、選択点の観測数・対象数・未記録と表](../demo-technical.png)

</details>

## オンラインジャケット画像

画像機能は任意で、プロファイルごとに初期状態では**オフ**です。**「画像設定」→「オンラインのジャケット画像を表示」** を選ぶと、表示ページのアルバムを照合します。手動の画像がある場合はそちらを優先します。

![画像の詳細。幾何学的なテスト画像、代表ジャケットの説明と出典](../demo-artwork.png)

*テスト用の自作図形であり、取得した実際のジャケットではありません。*

| | 仕組み |
| --- | --- |
| **送る情報** | その画面のアーティスト名・アルバム名を [MusicBrainz](https://musicbrainz.org/) へ、確定した作品グループIDを [Cover Art Archive](https://musicbrainz.org/doc/Cover_Art_Archive) と配信先のInternet Archiveへ送ります。通信先にはIPアドレスも伝わります。 |
| **送らない情報** | 元ZIP、プロファイル名、Spotify ID・認証情報、再生日時・回数、全履歴、手動画像、音源。 |
| **照会の上限** | 全ライブラリの一括照合はせず、表示ページにつき最大8つの異なる盤を順に処理。MusicBrainzへの問い合わせは1秒に1件以下。 |
| **出典・照合の限界** | 「出典」からMusicBrainzの作品グループを開けます。代表盤画像は聴いた国・版・再発盤と一致する保証はありません。複数候補、不明、取得失敗時は既定アイコンを表示。 |
| **停止** | 自動画像は30分有効のメモリキャッシュのみ。アプリ終了時に消えます。「オフにする」で取得停止・プロファイルの自動キャッシュを削除し、手動画像は保持します。送信済みの照会は取り消せません。 |

画像の権利は各権利者に帰属し、表示できることは再配布の許可を意味しません。

### オンライン取得が停止したら

| 状態 | 意味 |
| --- | --- |
| **実試行エラー** | 実際に問い合わせたものの失敗した盤。 |
| **未照会** | 後続の問い合わせを停止しており、まだ結果が不明の盤。画像がないという意味ではありません。 |
| **未発見・照合保留** | 結果は返ったものの画像が見つからない、または同定が不確かな盤。 |

アクセス制限（HTTP 429/503）、タイムアウト、接続失敗などで取得を一時停止します。ページ・プロファイルを移動しても、同じ保存先で再起動しても停止状態を引き継ぎます。待機期限を過ぎたら自分で **「再試行」** を押します。自動では再送しません。有効期間内の取得済み画像、手動画像、履歴集計は引き続き使えます。**「集計を40件表示」** なら新しい画像照会なしで広い一覧を確認できます。

**確認状況：** 公開サンプルの照会でHTTP 503と `X-RateLimit-Zone: global` が返り、サービス全体の一時的な制限を確認しました。旧版は未照会の盤まで失敗数に入る場合がありました。0.2.1では匿名テストで503を再現し、実試行エラー1件・未照会7件の区別、一時停止と手動再開を確認。**実サービスからのジャケット取得成功は未確認**です。アプリは外部サービスの制限を解除できません。

<details>
<summary>自分の画像を設定・差し替え・解除する</summary>

曲・アルバムのサムネイルから **「画像の詳細」→「補助設定 · 手動画像を管理」→「画像を選ぶ」**。曲個別の画像は同じ名義・盤名で共有した画像より優先されます。同名別盤の区別には曲個別、アルバムIDがある場合はアルバム固有を使えます。識別情報が足りない項目には設定できません。

PNG・JPEG・WebPの静止画（8 MiB以下、各辺6,000 px以下、1,200万画素以下）に対応。縦横比を保って長辺最大360 pxのPNGをプロファイルDBに保存します。元ファイル・ファイル名・パス・EXIFは保存せず、手動画像は外部に送信しません。

「画像を解除」はアプリ内の紐付けを消す操作で、元ファイルは変更しません。DBの空き領域や作成済みバックアップからの完全消去を保証しません。

</details>

## プライバシーと保存先

聴取履歴の分析・検索は端末内で完結し、任意の画像照合とは別です。公開ソース・配布版・README上に利用者のSpotify ZIP、DB、個人のランキングや画像、外部APIから取得した実際のジャケットは含めません。テレメトリーもアプリ独自の自動更新もありません。有効な曲・名義・アルバムIDのSpotifyボタンを選んだときだけ公式ページを既定ブラウザーで開きます。アプリ内再生はありません。

<details>
<summary>保存先・バックアップ・削除・ポータブル起動</summary>

| OS | 標準データフォルダー |
| --- | --- |
| Windows | `%LOCALAPPDATA%\local.listeningatlas.next` |
| macOS | `~/Library/Application Support/local.listeningatlas.next` |
| Linux | `${XDG_DATA_HOME:-~/.local/share}/local.listeningatlas.next` |

プロファイルごとにSQLite DBを分けます。暗号化保管庫ではないため、共有PCではOSのユーザーも分けてください。バックアップはアプリを終了し、データフォルダー全体をコピーします。利用中のDBだけをコピーしないでください。

書き込み可能な場所の実行ファイルに `--portable` を付けると、実行ファイル横の `ListeningAtlasNext.Data/` にプロファイルデータを保存します。WebViewのキャッシュ・表示設定はOS側に残る場合があります。全プロファイルの削除はNextを終了して、該当するNext専用フォルダーだけを削除します。元ZIPには影響しません。

</details>

## 開発と検証

<details>
<summary>ソースからビルドする</summary>

UIは **Svelte 5、TypeScript、Vite**、グラフは **Apache ECharts**、デスクトップ部分は **Tauri 2、Rust**、保存は **SQLite**。ファイル選択と集計はRustが担当します。

[OS別Tauri前提環境](https://v2.tauri.app/start/prerequisites/)、[固定Rustツールチェーン](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/blob/main/rust-toolchain.toml)、Node.js 24、pnpm 11.25.0を用意し、リポジトリルートで実行します。

```sh
pnpm install --frozen-lockfile
pnpm run check
pnpm run build
cargo test --manifest-path src-tauri/Cargo.toml --locked
pnpm exec tauri dev
```

配布候補のビルドは対応するOSで行います。

- Windows: `node scripts/native-build.mjs portable`
- macOS: `node scripts/native-build.mjs app`
- Linux: `node scripts/native-build.mjs deb`

[CI定義](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/blob/main/.github/workflows/native-preview.yml) と [検証履歴](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/actions/workflows/native-preview.yml) で確認できます。[Preview 7のCI](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/actions/runs/51683511862) は3OS全成功。Rustテスト133件合格・2件除外、UI 700条件・独立400条件、native IPC 26応答の旧値70,508の比較を確認。本人の記録は使用せず合成データを使っています。CIの通過は物理デスクトップでのGUI動作や署名・公証の保証ではありません。

</details>

<details>
<summary>プロジェクトの独立性・ライセンス通知・制約・不具合報告</summary>

- Nextは旧Listening Atlasと独立した新規プロジェクトです。旧版の画面や使い勝手から学びながらコード・資産を独立して実装し、旧版への上書き・データ移行は不要です。Spotify公式アプリではありません。
- 使用ライブラリのライセンス通知は配布ZIPの `THIRD_PARTY_NOTICES.txt` に同梱します。この通知はNext本体の再利用条件を定めるものではありません。
- 振り返り・発掘・技術データで表示できるのはエクスポートに含まれる項目だけです。欠測は0や低評価とは別です。
- [不具合報告](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/issues) にはOS、Nextの版、再現手順を添えてください。**個人のZIP・DB・ログ原文・履歴や名前が写った画像は添付しないでください。**

</details>

[配布版と変更履歴](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases) · [画像付きREADMEをGitHubで読む](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/blob/main/docs/readme/README.ja.md)
