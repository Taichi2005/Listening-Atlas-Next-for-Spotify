![Listening Atlas Next，薄荷色等高線封面](../atlas-cover.svg)

# Listening Atlas Next

[English](../../README.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · **[繁體中文](README.zh-TW.md)** · [한국어](README.ko.md)

**那段日子，你最常聽什麼？** 匯入 Spotify 提供的資料，就能在自己的電腦上循著時間線，回顧每月收聽時間、當時的排行榜，甚至逐筆檢視播放紀錄。不必連結 Spotify 帳戶，也不需要設定 API 金鑰。

`v0.6.2 · Preview 10` · `5 種介面語言` · `Windows / macOS / Linux`

**[下載桌面版 Preview 10 →](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/tag/atlas-next-v0.6.2-preview.10)**　·　[所有版本](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases)　·　[語言指南](../languages.md)　·　[首次匯入](#首次匯入)　·　[介面指南](#介面指南)　·　[隱私權與儲存](#隱私權與儲存)

![繁體中文概覽；使用匿名合成資料的實機畫面](../demo-language-zh-tw.png)

*所有畫面截圖都使用虛構資料及自製測試圖片，不含真實使用者的 Spotify 歷史紀錄，也不含外部服務取得的封面。*

## 下載

下表連結指向 [0.6.2 Preview 10](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/tag/atlas-next-v0.6.2-preview.10) 的安裝檔。若要使用其他版本，請在 [Releases](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases) 頁面展開 **Assets**，選擇適用於作業系統及處理器架構的 ZIP。**Source code** 是開發用原始碼，不含可執行的應用程式。

| 系統 | ZIP 下載 | SHA-256 | 解壓縮 ZIP 後 |
| --- | --- | --- | --- |
| **Windows · x64** | [Windows ZIP](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.6.2-preview.10/Listening-Atlas-Next-0.6.2-Windows-x64.zip) | [Windows SHA-256](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.6.2-preview.10/Listening-Atlas-Next-0.6.2-Windows-x64.zip.sha256) | 解壓縮整個資料夾，執行 `Listening Atlas Next.exe`。需要 WebView2 Runtime。 |
| **macOS · Apple Silicon** | [macOS ZIP](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.6.2-preview.10/Listening-Atlas-Next-0.6.2-macOS-arm64.zip) | [macOS SHA-256](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.6.2-preview.10/Listening-Atlas-Next-0.6.2-macOS-arm64.zip.sha256) | 將解壓縮的 `.app` 放入「應用程式」資料夾。本版以 macOS 11.0 以上的 Apple Silicon 為目標，不適用於 Intel Mac。其他版本請參閱各自的系統需求。 |
| **Ubuntu 24.04 · x64** | [Linux ZIP](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.6.2-preview.10/Listening-Atlas-Next-0.6.2-Linux-x64.zip) | [Linux SHA-256](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.6.2-preview.10/Listening-Atlas-Next-0.6.2-Linux-x64.zip.sha256) | 使用套件安裝程式開啟解壓縮的 `.deb`。需要 GTK 3、WebKitGTK 4.1；本版建置目標為 Ubuntu 24.04 / glibc 2.39。 |

請參閱 [發行說明](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/tag/atlas-next-v0.6.2-preview.10)，瞭解確切的驗證範圍及作業系統需求。

> [!IMPORTANT]
> 這是預覽版本。Windows 執行檔及 Linux 套件未簽署；macOS 僅有 ad-hoc 簽署，未使用 Developer ID 簽署且未經公證。已確認 Windows 實體桌面的 GUI 操作；尚未確認 macOS 與 Linux 實體桌面 GUI 的啟動。Preview 7 的 Linux CI 驗證了匿名合成資料於 Xvfb 虛擬顯示環境啟動 25 秒，並確認空白個人檔案的 SQLite `quick_check` 通過，這並非實體桌面測試。**請勿停用作業系統的安全保護。**

<details>
<summary>驗證下載的 ZIP 檔</summary>

開啟同一版本中與 ZIP 同名的 `.sha256` 檔案。Windows 可在 PowerShell 使用 `Get-FileHash -Algorithm SHA256 "ZIP檔名"`，macOS 使用 `shasum -a 256 "ZIP檔名"`，Linux 使用 `sha256sum "ZIP檔名"`。將取得的 64 個十六進位字元與校驗檔核對。不相符就不要執行該檔案。比對用途是檢查檔案損毀或拿錯版本，無法取代開發者簽署。

</details>

## 首次匯入

1. **向 Spotify 申請所需資料。** 到 [帳戶隱私權設定](https://www.spotify.com/account/privacy/) 的個人資料下載區，選取需要的類別。準備資料可能需要**數天至數週**。若已取得 ZIP 檔，可直接進入下一步。
2. **在 Next 中建立個人檔案。** 輸入僅供本機應用程式使用的名稱。家人或不同 Spotify 帳戶的資料請各自建立獨立檔案。
3. **選擇「匯入 ZIP」。** 直接選取 Spotify 提供的 ZIP 檔，**無須先解壓縮**。每次最多選取 3 個不同類別的 ZIP 檔；只有一種類別也能開始使用。原始 ZIP 檔不會被變更。

| 想檢視的內容 | 向 Spotify 申請的資料 |
| --- | --- |
| 數年來的變化、過去經常收聽的歌曲 | **延伸串流播放紀錄（Extended streaming history）**。適合分析比一般播放紀錄更長的期間，範圍以實際提供的資料為準。 |
| 已儲存的歌曲、播放清單、一般播放紀錄 | **帳戶資料（Account data）**。若含有 Spotify 官方年度摘要，也能檢視該年度回顧。 |
| 檔案選取時的位元率、網路連線方式、音訊輸出路徑 | **技術記錄資訊（Technical log information）**。實際記錄項目依使用環境而異。 |

不同類別的資料可稍後再匯入。一般 ZIP 匯入會拒絕已匯入的同種類別；不同帳戶請建立新的個人檔案；同一帳戶的新歷史 ZIP 可使用「預覽歷史更新」。自 0.4.0 起可在既有檔案中明確選擇只更新官方 Wrapped 或技術指標。如果已有延伸歷史紀錄，Next 會以其作為播放統計的主要歷史紀錄，不與一般歷史紀錄相加。[Spotify 官方：瞭解匯出資料](https://support.spotify.com/us/article/understanding-your-data/)

<details>
<summary>更新既有個人檔案，不替換收聽歷史紀錄</summary>

請先確認原始資料來自同一個 Spotify 帳戶。應用程式無法自動證明 ZIP 檔與帳戶所有者的身分相符。更新前請備份資料夾。

- **歷史更新（v0.6）：** 選擇與已匯入類別相同的新 Account 或 Extended 歷史 ZIP。先檢查更新前後涵蓋範圍、新增、重複、模糊待確認及保留筆數，再明確套用。依秒級正規媒體 URI、類別與時長的多重集合（含重複出現次數）比對；重疊期間精確度不足或衝突時不推測，保留待確認。不刪除舊記錄、不合計一般與延伸歷史。預覽在 30 分鐘內限用一次，套用時重新驗證 ZIP 和資料庫。資料變更、確認前取消或儲存失敗會復原。此次只更新歷史，其他 Account 資料須使用個別功能。無法自動證明帳戶所有人相同。 Account 歷史在先前已觀測的分鐘範圍內不相符的記錄原則上保留待定，範圍外明確無歧義的記錄可以追加。舊版 Extended 歷史使用已儲存的 UTC 秒，無法復原原始小數秒精度。
- **年度回顧：** 在年度頁面選擇新增或更新官方 Wrapped，選取一般 Account ZIP 或單獨的 `WrappedYYYY.json`。只替換所選資料所涵蓋年度的官方紀錄，其他年度、播放紀錄、備註、標記與圖片均會保留。官方資料尚未提供的年度，會將本人補充資料與 Next 獨立統計分開顯示。
- **技術資料：** 選取先前匯入的相同 Technical ZIP，即可補充新增支援的裝置作業系統、各網路連線方式的資料取得量、耗時等指標。應用程式會比對既有正規化技術觀測紀錄（含事件順序及重複項目）與推薦紀錄（含全部紀錄及重複項目），資料不符時拒絕更新；這無法證明 ZIP 檔每個位元組均一致，亦無法證明帳戶所有者的身分。原本的事件 ID、既有紀錄及其他資料不受影響。
- 所有更新均採資料庫交易處理；若在最終確認前失敗或取消，就不會更新，也不會變更原始 ZIP 檔。

</details>

### 顯示語言

支援 **日本語、English、简体中文、繁體中文與 한국어**。

使用畫面上方「顯示語言」即可切換，無須重新匯入資料；重新啟動後會保留選擇。預設語言為日文，選擇「跟隨系統（自動）」時會依環境語言選擇，若不支援則使用日文。切換語言不會變更歌曲名稱、藝人名稱、專輯名稱、播放清單名稱、本人補充資料或 Spotify 提供的原文，也不會改變日本時間（JST）的統計界線、播放時間、筆數、排名、URI、線上圖片取得的同意及暫停狀態、已儲存的個人檔案或標記。WebView 尚未讀取設定前的重複啟動或儲存位置警告會一併顯示五種語言；原生檔案選擇按鈕、日期選擇器等作業系統元件可能遵循系統語言。[五語使用指南](../languages.md)

<details>
<summary>比較五種介面語言的畫面</summary>

以下為相同 Windows 匿名合成個人檔案、在相同統計條件下切換介面語言的實機畫面。

| 日本語 | English |
| --- | --- |
| ![日文概覽](../demo-language-ja.png) | ![英文概覽](../demo-language-en.png) |
| **简体中文** | **繁體中文** |
| ![簡體中文概覽](../demo-language-zh-cn.png) | ![繁體中文概覽](../demo-language-zh-tw.png) |
| **한국어** | |
| ![韓文概覽](../demo-language-ko.png) | |

</details>

## 介面指南

**Preview 7（0.5.0）** 為介面文字、日期與數字、統計標籤、進度訊息、錯誤提示及原生檔案選擇說明新增五語支援。0.4.0 的歌曲、藝人、專輯與個別播放紀錄的詳細資訊、分開的年度摘要及擴充技術圖表，以及 0.3.0 的完整範圍時間軸和每日縮放功能均保留。

### Preview 8 新增六項本機工具

| 工具 | 用途 |
| --- | --- |
| **收聽習慣地圖** | 星期×時段熱力圖（JST）、觀測日與連續收聽日、日曆和工作階段。將時長歸至記錄結束時間；正時長記錄的相鄰結束時間差超過設定值（5～240 分鐘）即分段，不推測連續播放。 |
| **Atlas Studio** | 將任意期間製成收聽收據、最愛卡片或摘要圖片。儲存前預覽，預設顯示記錄中的曲目名、藝人名與專輯名（可切換匿名化），預設隱藏日期，絕不包含個人檔案名或識別碼；明確儲存正方形、直式或橫式 PNG，不取得外部圖片或自動分享。 |
| **發現留存** | 分別分析最初正時長播放記錄、推薦後的觀測及相隔 90 天後的回訪。30/90 天等重聽率顯示可判斷分母與觀測不足，不證明首次收聽、喜好或因果。 |
| **Time Machine** | 比較去年同一 ISO 週（週一開始、截至相同星期）、上一期間或任意兩個 JST 期間。顯示總量、排名變動及獨立趨勢；缺值不當作零，新進榜或離榜只指所選期間。 |
| **Mix Studio** | 設定已聽、未記錄、再發掘（90 天間隔）比例、10～100 首、藝人上限、近期排除與 seed。相同輸入與檔案可重現清單；不足不以其他類別補足。儲存 CSV 或 URI 文字清單，而非寫入 Spotify 播放清單。 |
| **安全歷史更新** | 預覽同一帳戶的新 ZIP，只確認明確新增記錄。保留既有記錄 ID、標記、本人補充、官方資料、圖片、其他來源和設定，不變更原始 ZIP 或 Spotify。 |

後續觀測窗內存在 URI 未知的正時長記錄，且未確認同一 URI 重聽時，視為無法判斷而從分母排除。非音樂記錄中的正規曲目 URI 只作為已有記錄的證據，不計入音樂播放或偏好。發現留存與 Mix 若超過各 20 萬個正規 URI 或名稱比對鍵、200 萬筆主要歷史正時長記錄、96 MiB 保留字串，將明確報錯而不會無聲截斷。

皆為依匯入記錄的描述性統計及規則候選，不播放或產生音樂，關閉線上封面亦可使用。只有明確選擇儲存位置時寫入檔案，不覆寫既有檔案，也不由應用程式自動上傳或分享。同步資料夾可能由作業系統等同步，分享前請確認所選資訊。CSV 對可能被試算表視為公式的文字進行安全處理。


<details>
<summary>聆聽習慣與 Time Machine</summary>

![聆聽習慣·合成資料範例](../demo-habits.png)

![Time Machine·合成資料範例](../demo-time-machine.png)

</details>

<details>
<summary>發掘留存與 Mix Studio</summary>

![留存率·合成資料範例](../demo-retention.png)

![Mix Studio 候選清單·合成範例](../demo-mix.png)

</details>

<details>
<summary>Atlas Studio 與安全歷史更新</summary>

![顯示合成記錄曲目名並隱藏日期的 Studio 預覽](../demo-studio.png)

![儲存於本機的合成聆聽收據](../demo-studio-receipt.png)

![合成橫向摘要圖](../demo-studio-card.png)

![合成 ZIP 安全更新預覽](../demo-history-update.png)

</details>

| 介面 | 用途 |
| --- | --- |
| **概覽** | 檢視依月、週、日的趨勢圖、所選範圍的熱門歌曲和藝人，以及延伸與一般歷史紀錄各自涵蓋的期間。 |
| **排行榜** | 比較播放時間、正播放時間的紀錄數、30 秒以上的播放紀錄、再次收聽天數、儲存狀態等，並開啟作品的收聽詳細資訊。 |
| **播放紀錄** | 依日期或歌曲名稱尋找當時的紀錄，分別檢視歌曲彙整及個別事件的來源、狀態與原因。時區為 JST。 |
| **音樂庫** | 檢視已儲存的歌曲。只有儲存、沒有播放的歌曲不計入播放次數。 |
| **播放清單** | 依原始清單名稱或歌曲搜尋，按照已儲存的收錄順序瀏覽。 |
| **年度回顧** | 分開檢視官方 Wrapped、本人確認後的補充資料，以及 Next 的曆年統計。 |
| **發掘** | 找出儲存清單、播放清單或推薦記錄中曾出現、但匯入的歷史未見播放的歌曲，或許久沒聽的歌曲，以及列入候選的理由。 |
| **技術資料** | 透過圖表比較位元率、資料取得量、音訊輸出路徑等，並確認母數、觀測數、缺測及單位。 |

*畫面截圖均為匿名合成資料的執行畫面，或已明確標示的介面模擬畫面。歌曲名稱、藝人名稱、圖片及數值均為虛構，不含真實使用者資料。*

<details>
<summary>新版概覽範例</summary>

![匿名 0.4 概覽：統計、播放時間第一名、各資料的涵蓋範圍及全域時間軸](../demo-dashboard.png)

</details>

### 從每月圖表深入到某一天

![概覽的月度完整範圍及每日縮放，下方時間軸仍保留全域資料](../demo-overview.png)

*上方為每月的完整範圍；下方選取某月後展開每日資料。底部仍保留整體的每月時間軸，可看出目前縮放的位置。圖為 0.3 的範例，後續版本仍保留完整範圍時間軸。*



上方「30 天」及「90 天」皆以今天為基準。分析較早的匯出資料時，可使用「末端 30 天」或「末端 90 天」，依紀錄最後一天為基準。

1. 在「概覽」的完整範圍軌道（依月）拖曳兩端控制點。也可移動所選範圍或使用 Ctrl＋滑鼠滾輪調整。
2. 點選月份或週次的長條／標籤，依日顯示目前縮放範圍與日期條件重疊的日期。
3. 若使用鍵盤，輸入開始日期、結束日期、選擇「粒度」，再選「顯示範圍」。也可使用月份／週次的選取欄，或數值明細中的「檢視每日資料」。
4. 「返回前一範圍」會回到前一層；「返回完整範圍」回到目前日期及類別條件所涵蓋的全域。

自動粒度會依時間範圍切換：62 天以下依日，63～126 天依週（週一開始），127 天以上依月。紀錄依 JST 統計，不推估跨越午夜的播放時間分配。僅有實際 0ms 的紀錄才顯示零。「無紀錄」「超出觀測範圍」「播放時間不明」是不同狀態，不以零填補；若只有部分播放時間已知，僅合計已知的時間。

### Preview 10 · 復原原始播放清單名稱

新匯入的 Account Data 會保留原始播放清單名稱、同名但獨立的清單及空清單。原文不會翻譯。只有原始資料沒有提供名稱或舊個人檔案尚未復原名稱時才顯示編號。

舊個人檔案可在播放清單頁面選擇名稱復原，並選取同一帳戶的原始 Account Data ZIP。先檢視數量及核對結果，再明確確認。應用程式會逐筆核對現有清單項目的六個標準化欄位、清單 ID、順序及重複項目；輸入變更、不一致、提交前取消或寫入失敗時不會覆寫現有清單。僅復原清單中繼資料，播放紀錄、歌曲及順序、標記、其他資料及設定保持不變。無法僅憑 ZIP 從技術上保證帳戶相同。舊資料中缺乏已儲存項目依據的空清單會保留為未處理，不加推測。無法確認的播放清單 URI 不會被推測，也不會向 Spotify 傳送請求或寫入資料。

![原名、同名獨立清單、空清單及缺名編號（合成原生介面）](../demo-playlists.png)

![原始名稱與本機 ID，不推測 Spotify 連結（合成原生介面）](../demo-playlist-detail.png)

![復原預覽與原始帳戶資料確認（匿名模擬介面範例）](../demo-playlist-restore.png)

### Preview 9 · 從日期深入至確切記錄時刻

於概覽從月份或週放大至日期，點選某日的圖柱或日期控制項即可查看 24 小時分布圖、當日歌曲排名與依時間排序的播放記錄。選取某小時會同步篩選該小時的排名與記錄，並顯示 60 分鐘分布；再選某分鐘即可檢視該分鐘內的確切記錄。完整範圍滑軌及外層期間、媒體條件保持不變，返回時恢復上一階段、選取內容及捲動位置。每筆記錄的已知播放時間全部歸入其記錄時刻（JST，通常是播放結束時刻），不推測跨越小時邊界的連續播放。實際 0 ms、時間未知、無記錄與觀測範圍外相互區別。可從目前範圍開啟歌曲詳細資料與單次播放詳細資料，缺少識別碼的記錄不按同名合併。

<details>
<summary>檢視小時、分鐘圖表與確切播放記錄</summary>

![合成聆聽日期的24小時圖](../demo-day-hours.png)

![選取小時放大到分鐘，選取12:34](../demo-day-minutes.png)

![確切的所選一分鐘與已知／未知時長筆數](../demo-day-selection.png)

![區分0毫秒與時長未知的合成時間排序播放記錄](../demo-day-records.png)

</details>

### 歌曲與播放紀錄的詳細資訊

從歷史紀錄、排行榜等頁面開啟歌曲的詳細資訊，可確認首次與最近一次播放、所選期間及全部紀錄期間、播放時間、正時間紀錄、30 秒以上、不同播放日期、資料依據、儲存／播放清單狀態，以及月度和年度變化。已有 ID 的歌曲只依該 URI 比對；ID 不明時，即使精確比對名稱等欄位，也不代表同一作品或錄音。個別播放紀錄同樣可開啟詳細資訊。只有有效的歌曲、藝人或專輯 ID 才會顯示 Spotify 連結，並只在使用者點選時開啟官方網頁，不會自動播放。

<details>
<summary>作品及播放紀錄的詳細資訊範例</summary>

![匿名歌曲詳細資訊：紀錄期間、播放、30 秒以上、依據、儲存與播放清單、作品 URI](../demo-detail.png)

</details>

### 年度回顧

年度選擇器下方可直接跳至「官方 Wrapped」「歷史紀錄統計」「本人補充」。官方 Wrapped、本人確認過的資料與 Next 依匯入主要歷史紀錄計算的曆年度統計相互獨立，其資料依據如下。

不以本人補充或推估結果覆寫官方排名及數值。Spotify 官方統計期間與規則可能不同於曆年（[2025 Wrapped 統計準則](https://newsroom.spotify.com/2025-12-03/how-your-wrapped-is-made/)）。若沒有名稱但有官方排名、ID 或數值，則保留已提供內容，不猜測其名稱。

- 只有同一 URI 能對應唯一已匯入的名稱時，才顯示本機比對的名稱。
- Daylist 概念詞僅在同一年度、同一概念 ID 且唯一對應詞時，顯示為**參考候選**，不視為官方曲風名稱。
- 2025 年 Club 與 Role 的代碼，僅在符合 [Spotify 官方 2025 Wrapped 專區](https://newsroom.spotify.com/2025-wrapped/) 及 [官方 Club 說明](https://newsroom.spotify.com/2025-12-03/wrapped-clubs-overview/) 公開的名稱在大小寫及分隔符號正規化後完全相符，才顯示對應名稱。未確認代碼或其他年度不推測。
- 本人補充儲存在本機個人檔案，可新增、編輯或移除，也可記錄官方資料尚未提供的年度。若連結至官方排名，須有相符的識別碼。官方匯出資料未包含的內容（含本人依官方畫面截圖填寫的資訊）都屬本人補充，不視為官方數值。

<details>
<summary>年度獨立統計、官方 Wrapped 和本人補充範例</summary>

![匿名 2025 年範例：獨立曆年統計、官方摘要、測試用本人補充曲風名稱明確分開](../demo-year.png)

若同一 URI 有多個紀錄名稱，將保留排名、ID 與收聽詳細資訊，不推測名稱。測試用的本人補充資料附有官方識別碼的依據。

</details>

### 發掘

<details>
<summary>檢視候選作品的理由</summary>

![深色主題的發掘頁面，匿名模擬 HTTP 429 後仍可顯示手動與已取得的圖片、來源、規則評分和依據](../demo-discovery.png)

此圖為 0.2.1 所新增的暫停行為範例。暫停連線後仍可顯示手動圖片及已取得的圖片。測試使用縮短的等待時間；實際等待至少 60 秒，並依外部服務指示或錯誤原因而定。

「未記錄」僅表示匯入的紀錄未發現相符的播放，並不代表從未聽過該歌曲。加上的候選標記僅儲存在該個人檔案中。

</details>

### 技術資料

<details>
<summary>檢視觀測數與母數</summary>

![匿名的所選檔案位元率每週 100% 組成圖、選取點依據、觀測數、對象數、未記錄與數值表](../demo-technical.png)

| 指標範例 | 單位及解讀 |
| --- | --- |
| 檔案選取與 Wi-Fi／行動網路設定 | 以 **kbps** 比較選取值、偏好值等；設定值不代表實際聽到的音質。 |
| 資料取得量 | Download 事件依路徑或網路連線方式區分的 **MiB**（1 MiB = 1,048,576 B）。屬不同分類向度，不推估整體網路流量或實際傳輸速率。 |
| 輸出、裝置、連線 | 分別顯示回報的輸出路徑區間、主要歷史紀錄中的裝置類別、連線方式及裝置間轉移結果的紀錄數。 |
| 品質與錯誤 | 耗時單位為 **ms**；顯示播放中斷、重試、錯誤及嚴重錯誤標記等回報件數，不推測其原因。 |

組成比例圖以對應事件類別的總數為分母，將未記錄也納入 100% 的完整組成。位元率偏好值與選取值、OS 與路徑等，僅在同一事件有依據時才比較。尚未匯入新指標的個人檔案會顯示缺測，可依「更新既有個人檔案」的步驟補充。

「時間趨勢」及「延遲和錯誤」可於「技術資料粒度」切換依日、週或月（JST，週一開始）。圖表會反映日期篩選，不受明細表搜尋或分頁影響；時間序列最多顯示最近 200 個期間。從「圖表數值及觀測總數」可檢視數值、觀測數、對象數、缺測、最小值和最大值（視需要水平捲動表格）。實際量測的零仍為零；沒有分母的期間留白。組成比例圖的缺測納入未記錄分類的母數。不會在沒有依據時串接事件、推估實際聽感音質、傳輸速率或錯誤成因。

</details>

## 線上專輯封面

**不必自己逐張準備封面。** 線上圖片預設關閉。只在想使用的個人檔案開啟「顯示線上封面圖片」後，才會自動比對目前頁面的專輯；已手動設定的圖片優先顯示。

![圖片詳細資訊及代表性封面來源；幾何圖形為測試用圖案，非外部取得的封面](../demo-artwork.png)

*畫面中的幾何圖形為測試繪製，並非外部服務取得的實際專輯封面。*

- **比對服務：** 將目前頁面需要的**藝人名稱和專輯名稱**傳送給 [MusicBrainz](https://musicbrainz.org/)。將比對成功的作品群組 ID 傳送至 [Cover Art Archive](https://musicbrainz.org/doc/Cover_Art_Archive) 及提供圖片的 Internet Archive，以取得封面。如同一般網路連線，連線對象也會得知來源 IP 位址。
- **不會傳送：** 原始 ZIP、個人檔案名稱、Spotify ID 及認證資訊、播放日期時間與次數、完整歷史紀錄、手動選擇的圖片或音訊。不會批次比對整個音樂庫；相同專輯合併處理，每個顯示頁面最多依序查詢 8 張專輯。MusicBrainz 查詢頻率每秒不超過 1 次。
- **來源與限制：** 可從「來源」開啟對應的 MusicBrainz 作品頁面。顯示的圖片是代表作品的封面，無法保證與實際聽過的國家、版本或再版專輯封面一致。若有多個候選、未找到圖片或連線失敗，保留預設圖示。已實際嘗試但失敗與根本尚未查詢是不同狀態。
- **快取與停止：** 自動取得的圖片僅快取於記憶體，有效時間為 30 分鐘，結束應用程式時刪除。關閉後停止該個人檔案的自動圖片顯示、取得，並清除其自動圖片快取；手動圖片保留。已傳送的查詢無法撤回。圖片權利歸各權利人所有，能顯示並不代表取得轉載授權。

### 線上取得暫停時

- **實際嘗試發生錯誤：** 已送出查詢，但因連線錯誤等原因未取得圖片。
- **未查詢：** 後續查詢已暫停，結果仍未知，並非表示專輯沒有圖片。
- **未找到／待比對：** 已檢查搜尋或比對結果，但沒有找到圖片或作品身分不確定，因而無法顯示。

若發生 HTTP 429、503、逾時或連線失敗，會暫停向外部服務送出取得請求。切換個人檔案或頁面、在相同儲存位置重新啟動應用程式，也會保留暫停狀態。即使等待期限已過，也不會自動重新傳送。請在畫面所示期限過後手動選擇**「重試」**。快取中的已取得圖片、手動圖片與歷史統計仍可使用；選擇**「顯示 40 筆統計結果」**可檢視更多清單，而不發出新圖片查詢。

**目前驗證狀態：** 查詢公開範例時，MusicBrainz 回傳 HTTP 503 及 `X-RateLimit-Zone: global`，確認服務整體受到暫時限制。較早版本可能將尚未查詢的專輯也計入失敗數；0.2.1 以匿名合成測試重現相同 503，驗證實際嘗試錯誤 1 筆與未查詢 7 筆的區分、暫停及手動恢復。**尚未確認能從實際服務成功取得封面圖片。** 應用程式無法解除外部服務本身的使用限制。

<details>
<summary>輔助功能：使用、替換或移除自己的圖片</summary>

點選歌曲或專輯縮圖，依序開啟「圖片詳細資訊」→「輔助設定 · 管理手動圖片」→「選擇圖片」。**單曲設定**會優先於**相同藝人與專輯名稱共用**的圖片。若要區分同名的不同版本，請使用單曲設定；有專輯 ID 的項目可用「專輯專屬」。識別資訊不足的項目無法設定。

支援 PNG、JPEG、WebP 靜態圖片（8 MiB 以下、每邊 6,000 px 以下、1,200 萬像素以下）。保留原始長寬比，轉成長邊不超過 360 px 的 PNG，儲存至該個人檔案的資料庫。不會儲存原始檔、檔名、路徑或 EXIF 資訊，亦不會將手動圖片傳送至外部。

「移除圖片」只會移除應用程式內的設定，不會更動原始檔；不保證已從資料庫的閒置空間或既有備份完全清除。

</details>

## 隱私權與儲存

收聽紀錄的統計與搜尋均在裝置內完成，與選用的線上圖片比對相互獨立。公開原始碼、發行版本及本頁面不含使用者的 Spotify ZIP、個人檔案資料庫、私人排行榜或圖片，也不含 API 取得的實際封面圖片。沒有遙測或應用程式自行更新功能。

只有項目具有有效的歌曲、藝人或專輯 ID，且使用者親自選擇 Spotify 按鈕時，才會在預設瀏覽器開啟對應官方網頁。應用程式內不會取得或播放音訊。

<details>
<summary>資料儲存位置、備份、刪除及可攜式啟動</summary>

| 系統 | 預設資料夾 |
| --- | --- |
| Windows | `%LOCALAPPDATA%\local.listeningatlas.next` |
| macOS | `~/Library/Application Support/local.listeningatlas.next` |
| Linux | `${XDG_DATA_HOME:-~/.local/share}/local.listeningatlas.next` |

每個個人檔案分別使用 SQLite 資料庫。這並不是加密保管庫；共用電腦時也請分別使用作業系統的使用者帳戶。備份前先結束應用程式，再複製上述整個資料夾。不要只複製正在使用中的資料庫檔。

將可執行檔放在可寫入的位置，並加上 `--portable` 參數啟動，就會將個人檔案資料儲存到執行檔旁的 `ListeningAtlasNext.Data/` 資料夾。WebView 快取及顯示設定可能仍會留在作業系統的儲存位置。若要刪除全部個人檔案，先結束應用程式，再只刪除**對應的 Next 專用資料夾**。原始 ZIP 檔不受影響。

</details>

## 開發、驗證及問題回報

<details>
<summary>開發環境、建置與 CI</summary>

介面：**Svelte 5 / TypeScript / Vite**；圖表：**Apache ECharts**；桌面部分：**Tauri 2 / Rust**；儲存：**SQLite**。檔案選擇及統計由 Rust 負責。

### 程式碼儲存庫結構

| 位置 | 內容 |
| --- | --- |
| `src/` | 應用程式介面、圖表與語言字典 |
| `src-tauri/` | 原生應用程式、本機儲存與分析；所有應用程式圖示及 [SVG 原稿](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/blob/main/src-tauri/icons/app-icon.svg) 皆位於 `src-tauri/icons/` |
| `docs/` | 說明文件和匿名畫面截圖；各語言 README 位於 `docs/readme/` |
| `scripts/`、`tests/`、`.github/workflows/` | 建置與封裝工具、合成資料回歸測試及 CI |

根目錄保留英文 README、.gitignore、相依性資訊清單與鎖定檔、HTML 進入點、Rust 工具鏈及 Vite/Svelte/TypeScript 設定，讓標準開發工具正常自動辨識。

### 本機建置與測試

備妥 [Tauri 各作業系統的必要條件](https://v2.tauri.app/start/prerequisites/)、[固定版本的 Rust 工具鏈](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/blob/main/rust-toolchain.toml)、Node.js 24、pnpm 11.25.0，於程式碼儲存庫根目錄執行：

```sh
pnpm install --frozen-lockfile
pnpm run check
pnpm run build
cargo test --manifest-path src-tauri/Cargo.toml --locked
pnpm exec tauri dev
```

發行版本在各作業系統分別執行 `node scripts/native-build.mjs portable`（Windows）、`node scripts/native-build.mjs app`（macOS）、`node scripts/native-build.mjs deb`（Linux）。可透過 [CI 定義](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/blob/main/.github/workflows/native-preview.yml) 及 [執行紀錄](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/actions/workflows/native-preview.yml) 檢視三平台建置與匿名合成資料驗證範圍。CI 通過不保證實體裝置 GUI、簽署或公證。

</details>

<details>
<summary>Preview 7 的驗證範圍</summary>

[發行說明](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/tag/atlas-next-v0.5.0-preview.7) 記錄本版本的測試範圍，包括 Windows 原生匿名個人檔案的 26 項主要 IPC 回傳資料中 70,508 個既有值的比對、五種語言切換及重啟保留；Rust 單元測試 133 項通過、2 項僅限本機的測試預設略過；匿名介面共 700 項條件的驗證（新增 400 項、既有 300 項），另有獨立正式 dist 的 400 項條件驗證；同一提交的[三平台 CI 建置](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/actions/runs/51683511862)均成功。Linux 另以匿名 Xvfb 虛擬顯示環境啟動 25 秒，並通過空白個人檔案的 SQLite `quick_check`。macOS／Linux 實體 GUI、簽署及公證的限制如上所述；實際線上服務封面取得仍未確認。

Preview 8 本機驗證：Rust 一般測試 168 項通過（明確忽略 4 項），另行執行的 12 萬筆歷史更新測試亦通過。5 種語言、5 種寬度共通過 950 項 UI 條件，獨立編譯版通過 300 項 UI 條件與 131 項額外操作，Studio 通過 25 項版面／語言條件及 90 個 PNG 案例。最終 Windows 原生版的 26 個既有 IPC 回應共 83,447 個值均一致；於隔離合成資料的實際檔案對話框驗證 ZIP 預覽／套用、PNG、CSV、URI 清單儲存與取消。公開測試與畫面未使用個人記錄或實際外部封面查詢。確切的 CI 及發行套件驗證結果請見 Preview 8 發行說明。

Preview 9 本機驗證：Rust 一般測試 177 項通過（明確忽略 5 項），另行執行的匿名 12 萬筆歷史更新測試，以及 Windows 原生 32 個既有 IPC 回應共 178,626 個值的完全一致性比對均通過。已驗證合成閏日、小時與分鐘區間、歌曲與單次播放詳細資料、原縮放及選取復原、5 種語言、重新啟動與離線行為。Studio 通過 25 項版面／語言條件、90 個顯示名稱的 PNG 與 5 個匿名 PNG，驗證預設顯示名稱、預設隱藏日期、可選匿名化及預覽／儲存一致性。最終獨立 UI、CI 與發行套件驗證結果請見 Preview 9 發行說明。 既有 950 項 UI 條件與新增 150 項日內詳細資料條件通過；最終版面調整後再驗證新增 150 項與既有時間軸／縮放重點 20 項，外部瀏覽器請求及頁面例外均為 0。

Preview 10 本機驗證：191 項 Rust 一般測試通過（明確略過 6 項），另行的匿名 12 萬筆歷史更新測試，以及與 Preview 9 的 34 個未變動 Windows 原生 IPC 回應、220,274 個純量值比較皆通過。已驗證刻意修改的播放清單回應、原名、同名不同 ID、空清單及名稱缺失、搜尋、五種語言、重新啟動和離線行為。既有 1,100 項及新增 150 項匿名 UI 條件通過；最終獨立 UI、CI 和發佈包驗證範圍見發行說明。本次復原功能的最終原生檔案選取確認及取消尚未驗證，匿名模擬介面與 Rust 交易復原測試通過。

</details>

<details>
<summary>授權、已知限制及問題回報</summary>

- Next 是與原 Listening Atlas 獨立的新專案。參考舊版的顯示方式及使用體驗，但程式碼與素材皆獨立實作，不必覆寫舊版或移轉其資料。這不是 Spotify 官方應用程式。
- 發行 ZIP 包含各程式庫的授權通知 `THIRD_PARTY_NOTICES.txt`。該通知並非 Next 本體再利用的授權條件。
- 若匯出資料不含相關紀錄，年度回顧、發掘及技術資料就無法呈現對應內容。缺值與零值或低評價是不同的。
- [回報問題](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/issues) 時請附上作業系統、應用程式版本及重現步驟。**請勿附上個人的 ZIP、資料庫、原始記錄、收聽歷史或含有私人名稱的截圖。**

</details>

[發行版本及更新紀錄](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases)　·　[在 GitHub 閱讀完整 README](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/blob/main/docs/readme/README.zh-TW.md)
