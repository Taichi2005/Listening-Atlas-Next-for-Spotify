![Listening Atlas Next，薄荷色等高线封面](../atlas-cover.svg)

# Listening Atlas Next

[English](../../README.md) · [日本語](README.ja.md) · **[简体中文](README.zh-CN.md)** · [繁體中文](README.zh-TW.md) · [한국어](README.ko.md)

**那段日子，你最常听什么？** 导入 Spotify 提供的数据，就能在自己的电脑上沿着时间线回顾每月收听时长、当时的排行榜，甚至逐条查看播放记录。不需要关联 Spotify 账户，也不需要设置 API 密钥。

`v0.6.2 · Preview 10` · `5 种界面语言` · `Windows / macOS / Linux`

**[下载桌面版 Preview 10 →](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/tag/atlas-next-v0.6.2-preview.10)**　·　[全部版本](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases)　·　[语言指南](../languages.md)　·　[首次导入](#首次导入)　·　[界面指南](#界面指南)　·　[隐私与存储](#隐私与存储)

![简体中文概览；使用匿名合成数据的实机界面](../demo-language-zh-cn.png)

*所有截图均使用虚构数据和自制测试图片，不包含真实用户的 Spotify 历史，也不包含从外部服务获取的封面。*

## 下载

下表链接指向 [0.6.2 Preview 10](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/tag/atlas-next-v0.6.2-preview.10) 的安装文件。在其他版本的 [Releases](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases) 页面，展开 **Assets**，选择与操作系统和处理器架构匹配的 ZIP。**Source code** 是开发用源代码，不包含可运行的应用程序。

| 系统 | 下载 ZIP | SHA-256 | 解压 ZIP 后 |
| --- | --- | --- | --- |
| **Windows · x64** | [Windows ZIP](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.6.2-preview.10/Listening-Atlas-Next-0.6.2-Windows-x64.zip) | [Windows SHA-256](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.6.2-preview.10/Listening-Atlas-Next-0.6.2-Windows-x64.zip.sha256) | 解压整个文件夹，运行 `Listening Atlas Next.exe`。需要 WebView2 Runtime。 |
| **macOS · Apple Silicon** | [macOS ZIP](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.6.2-preview.10/Listening-Atlas-Next-0.6.2-macOS-arm64.zip) | [macOS SHA-256](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.6.2-preview.10/Listening-Atlas-Next-0.6.2-macOS-arm64.zip.sha256) | 将解压的 `.app` 放入“应用程序”文件夹。本版目标为 macOS 11.0 及以上的 Apple Silicon，不适用于 Intel Mac。其他版本请查阅各自系统要求。 |
| **Ubuntu 24.04 · x64** | [Linux ZIP](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.6.2-preview.10/Listening-Atlas-Next-0.6.2-Linux-x64.zip) | [Linux SHA-256](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.6.2-preview.10/Listening-Atlas-Next-0.6.2-Linux-x64.zip.sha256) | 使用软件包安装器打开解压出的 `.deb`。需要 GTK 3、WebKitGTK 4.1；本版构建目标为 Ubuntu 24.04 / glibc 2.39。 |

请参阅 [发行说明](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/tag/atlas-next-v0.6.2-preview.10) 了解准确的验证范围及系统要求。

> [!IMPORTANT]
> 这是预览版本。Windows 可执行文件和 Linux 软件包未签名；macOS 只有 ad-hoc 签名，没有 Developer ID 签名或公证。已验证 Windows 实体桌面的 GUI 操作；macOS 和 Linux 实体桌面的 GUI 启动尚未确认。Preview 7 的 Linux CI 验证了使用匿名合成资料在 Xvfb 虚拟显示环境启动 25 秒，以及空个人档案的 SQLite `quick_check`，这并非实体桌面测试。**请勿关闭操作系统的安全保护。**

<details>
<summary>验证下载的 ZIP 文件</summary>

打开同一版本中与 ZIP 同名的 `.sha256` 文件。Windows 使用 PowerShell 的 `Get-FileHash -Algorithm SHA256 "ZIP文件名"`，macOS 使用 `shasum -a 256 "ZIP文件名"`，Linux 使用 `sha256sum "ZIP文件名"`。将得到的 64 位十六进制字符串与校验文件对比。若不一致，不要运行该文件。此校验用于发现文件损坏或下载错版，不能代替开发者签名。

</details>

## 首次导入

1. **向 Spotify 申请所需数据。** 前往 [账户隐私设置](https://www.spotify.com/account/privacy/)，在下载个人数据的区域选择所需类别。准备数据可能需要**数天至数周**。已有 ZIP 文件的读者可直接进入下一步。
2. **在 Next 中创建个人档案。** 输入仅用于本地应用的名称。家庭成员或不同 Spotify 账户的数据应分别使用独立档案。
3. **选择“导入 ZIP”。** 直接选择 Spotify 提供的 ZIP，**不用先解压**。每次最多选择 3 个不同类型的 ZIP，只选择一种也可以开始。原始 ZIP 不会被修改。

| 想查看的内容 | 应向 Spotify 申请的数据 |
| --- | --- |
| 多年来的变化、以前经常听的歌曲 | **扩展流媒体播放记录（Extended streaming history）**。适合分析比常规播放记录更长的时间，范围以实际提供的数据为准。 |
| 已保存歌曲、播放列表、常规播放记录 | **账户数据（Account data）**。如果包含 Spotify 官方年度摘要，也能查看相应年份的回顾。 |
| 文件选择时的比特率、连接方式、音频输出路径 | **技术日志信息（Technical log information）**。实际记录的项目因使用环境而异。 |

不同类型的数据可以以后补充。常规 ZIP 导入会拒绝已导入的同种文件；若为不同账户，请建立新的个人档案；同一账户的新历史 ZIP 可使用“预览历史更新”。0.4.0 起支持在现有档案中明确选择仅更新官方 Wrapped 或技术指标。扩展历史存在时，Next 用它作为播放统计的主历史，不会与常规记录相加。[Spotify 官方：了解导出数据](https://support.spotify.com/us/article/understanding-your-data/)

<details>
<summary>更新现有个人档案，不替换收听历史</summary>

先确认原始资料属于同一 Spotify 账户。应用无法自动证明 ZIP 与账户所有者的身份一致。更新前请备份数据文件夹。

- **历史更新（v0.6）：** 选择与已导入类型一致的新 Account 或 Extended 历史 ZIP。先检查更新前后覆盖范围、待新增、重复、含糊待确认和保留记录数，再明确确认应用。按秒级规范媒体 URI、类别与时长的多重集合（含重复出现次数）比对；重叠期间精度不足或冲突时不猜测，予以保留待确认。不会删除旧记录或合并常规与扩展历史。预览有效期 30 分钟且只能使用一次，应用时重新核验 ZIP 和数据库。输入变更、提交前取消或保存失败将回滚。本操作仅更新历史，其他 Account 数据须使用相应功能。不能自动证明账户归属相同。 Account 历史在此前已观测的分钟范围内不匹配的记录原则上保留待定，范围外明确无歧义的记录可以追加。旧版 Extended 历史使用已保存的 UTC 秒，无法恢复原始小数秒精度。
- **年度回顾：** 在年度页面选择添加或更新官方 Wrapped，选取常规 Account ZIP 或单独的 `WrappedYYYY.json`。仅替换所选材料涉及年份的官方记录；其他年份、播放历史、备注、标记、图片均保留。没有官方数据的年份，个人补充记录和 Next 独立计算的结果会与官方数据分开显示。
- **技术数据：** 重新选择先前导入的同一个 Technical ZIP，可补充新支持的设备操作系统、按网络连接分类的数据获取量、耗时等指标。应用会核对原有规范化技术观测记录（包括事件顺序及重复项）和推荐记录（包括全部记录及重复项），不匹配时拒绝更新；这并不能证明原 ZIP 的每个字节完全一致，也不能证明账户所有者身份。原事件 ID、已有记录和其他资料保持不变。
- 所有更新均使用数据库事务，最终确认前若失败或取消，不进行更新，也不会修改原始 ZIP。

</details>

### 显示语言

**日本語、English、简体中文、繁體中文和 한국어** 均受支持。

在页面上方的“显示语言”中切换即可，无需重新导入数据；选择会在重启后保留。默认语言为日语，“跟随系统（自动）”会根据环境语言选择，若不支持则使用日语。切换语言不改变歌曲名、艺人名、专辑名、播放列表名、本人补充记录或 Spotify 提供的原始内容，也不改变日本时间（JST）的统计边界、时长、次数、排名、URI、图片获取同意和暂停状态，以及已保存的个人档案和标记。WebView 尚未读取设置时出现的重复启动或存储位置警告会同时显示五种语言；系统原生的文件选择按钮、日期控件等可能遵循操作系统语言。[五语言使用指南](../languages.md)

<details>
<summary>比较五种界面语言</summary>

以下为同一 Windows 匿名合成档案在完全相同统计条件下切换界面语言的实机截图。

| 日本語 | English |
| --- | --- |
| ![日语概览](../demo-language-ja.png) | ![英语概览](../demo-language-en.png) |
| **简体中文** | **繁體中文** |
| ![简体中文概览](../demo-language-zh-cn.png) | ![繁體中文概览](../demo-language-zh-tw.png) |
| **한국어** | |
| ![韩语概览](../demo-language-ko.png) | |

</details>

## 界面指南

**Preview 7（0.5.0）** 为界面文字、日期和数字、统计标签、进度消息、错误提示及原生文件选择说明添加五语言支持。0.4.0 的歌曲、艺人、专辑及单条播放记录详情、独立的年度摘要及扩展技术图表，以及 0.3.0 的全范围时间轴和每日缩放功能仍然可用。

### Preview 8 新增六项本地工具

| 工具 | 用途 |
| --- | --- |
| **收听习惯地图** | 星期×时段热力图（JST）、观测日及连续收听日、日历和会话。将时长归到记录结束时间；正时长记录的相邻结束时间间隔超过设置值（5～240 分钟）时分割会话，不推测连续播放。 |
| **Atlas Studio** | 将任意期间做成收听小票、最爱卡片或总结图片。保存前预览，默认显示记录中的曲名、艺人名和专辑名（可切换匿名化），默认隐藏日期，且绝不包含个人档案名称或标识；明确保存正方形、竖版或横版 PNG，不获取外部图片或自动分享。 |
| **发现留存** | 独立分析首次正时长播放记录、推荐后的观测和间隔 90 天后的回访。30/90 天等重听率显示可判断分母和观测不足，不证明首次收听、喜好或因果关系。 |
| **Time Machine** | 对比去年同一 ISO 周（周一开始、截至相同星期）、前一期间或任意两个 JST 期间。查看总量、排名变动与独立趋势；缺失不当作零，新上榜或离榜仅指所选期间。 |
| **Mix Studio** | 设置已听、未记录、再发现（90 天间隔）比例、10～100 首、艺人上限、近期排除及 seed。相同输入和档案重现列表；不足不擅自用其他类别凑齐。保存 CSV 或 URI 文本列表，不写入 Spotify 播放列表。 |
| **安全历史更新** | 预览同一账户的新 ZIP，仅确认明确的新增记录。保留既有记录 ID、标记、本人补充、官方资料、图片、其他来源和设置，不改变原始 ZIP 或 Spotify。 |

若后续观测窗内存在 URI 未知的正时长记录、且没有确认同一 URI 重听，则按无法判断从分母中排除。非音乐记录中的规范曲目 URI 只作为已有记录的证据，不计入音乐播放或偏好。发现留存与 Mix 各项超过 20 万个规范 URI 或名称匹配键、200 万条主历史正时长记录、96 MiB 保留字符串时，明确报错而非静默截断。

全部为基于导入记录的描述性分析和规则候选，不播放或生成音乐；关闭在线封面也可使用。只有明确选择保存位置才写文件，不覆盖现有文件、不由应用自动上传或分享。同步文件夹可能由操作系统等同步，分享前请检查所选信息。CSV 对可能被表格当作公式的文本进行安全处理。


<details>
<summary>收听习惯和 Time Machine</summary>

![收听习惯·合成数据示例](../demo-habits.png)

![Time Machine·合成数据示例](../demo-time-machine.png)

</details>

<details>
<summary>发现留存和 Mix Studio</summary>

![留存率·合成数据示例](../demo-retention.png)

![Mix Studio 候选列表·合成示例](../demo-mix.png)

</details>

<details>
<summary>Atlas Studio 和安全历史更新</summary>

![显示合成记录的曲名并隐藏日期的 Studio 预览](../demo-studio.png)

![本地保存的合成收听小票](../demo-studio-receipt.png)

![合成横向总结图](../demo-studio-card.png)

![合成 ZIP 安全更新预览](../demo-history-update.png)

</details>

| 界面 | 用途 |
| --- | --- |
| **概览** | 查看按月、周、日的趋势图、所选范围内的热门歌曲及艺人，以及扩展和常规历史各自的覆盖范围。 |
| **排行榜** | 比较播放时长、正时长记录数、30 秒以上的播放、再次收听天数、保存状态等，打开作品收听详情。 |
| **播放历史** | 按日期或歌曲名查找当时的记录，分别查看歌曲汇总和单次事件的来源、状态及原因。时间为 JST。 |
| **音乐库** | 查看已保存的歌曲。仅保存而没有播放的歌曲不计入播放次数。 |
| **播放列表** | 按原始列表名称或歌曲搜索，并按已存储的收录顺序浏览。 |
| **年度回顾** | 分别查看官方 Wrapped、本人确认后补充的资料，以及 Next 的自然年统计。 |
| **发掘** | 查找保存、播放列表或推荐日志中已出现但导入历史未见播放的歌曲、久未收听的歌曲，并了解候选理由。 |
| **技术数据** | 对比比特率、数据获取量、音频输出路径等图表，同时检查总数、观测数、缺失值和单位。 |

*截图均为匿名合成数据的运行画面或明确标注的 UI 模拟画面。歌曲名、艺人、图片及数值均属虚构，不含真实用户资料。*

<details>
<summary>新版概览示例</summary>

![匿名 0.4 概览：统计、播放时长排名首位、资料覆盖范围和全范围时间轴](../demo-dashboard.png)

</details>

### 从月度图表深入到某一天

![概览中的月度全范围和日度缩放，底部时间轴仍保留整体数据](../demo-overview.png)

*上方为月度全范围，下方选中某月后展开到每日；底部仍保留整体月度时间轴，用于定位当前缩放位置。图为 0.3 的示例，后续版本仍保留全范围时间轴。*



上方的“30 天”和“90 天”以当天为基准。分析较早的导出资料时，可用“末尾 30 天”或“末尾 90 天”，以记录最后一天为基准。

1. 在“概览”的全范围轨道（月度）上拖动两端控制点，也可移动范围或使用 Ctrl＋鼠标滚轮。
2. 点击月份或周次的柱形／标签，按日显示当前缩放范围与日期条件相交的日期。
3. 使用键盘时，输入开始日期、结束日期并选择“粒度”，点击“显示范围”。也可使用月份／周次选择器，以及数值明细中的“查看每日数据”。
4. “返回上一范围”返回前一级；“返回完整范围”则回到当前日期及类型条件下的全范围。

自动粒度根据时间范围切换：62 天及以下按日，63～126 天按周（周一开始），127 天及以上按月。统计基于 JST，不推算跨越午夜的播放时长分配。仅当存在实际记录的 0ms 时才显示零。“无记录”“超出观测范围”“时长未知”是不同状态，不以零填充；当部分播放时长未知时，仅合计已知部分。

### Preview 10 · 恢复原始播放列表名称

新导入的 Account Data 会保留原始播放列表名称、名称相同但独立的列表以及空列表。原始文本不会翻译。只有原资料未提供名称或旧配置文件尚未恢复名称时才显示编号。

旧配置文件可在播放列表页面选择名称恢复，并选择同一账户的原始 Account Data ZIP。先查看数量及核对结果，再明确确认。应用会逐条比对已有列表项目的六个规范化字段、列表 ID、顺序与重复项；输入变更、不一致、提交前取消或写入失败均不会覆盖原列表。仅恢复列表元数据，播放历史、歌曲与顺序、标记、其他资料及设置保持不变。无法仅凭 ZIP 从技术上保证账户相同。旧数据中缺乏已存储项目依据的空列表会保留为未处理，不作推测。不会推测真实播放列表 URI，也不会向 Spotify 发送请求或写入数据。

![原名、同名独立列表、空列表和缺名编号（合成原生界面）](../demo-playlists.png)

![原始名称和本地 ID，不推测 Spotify 链接（合成原生界面）](../demo-playlist-detail.png)

![恢复预览与原始账户资料确认（匿名模拟界面示例）](../demo-playlist-restore.png)

### Preview 9 · 从日期细化到准确记录时刻

在概览中从月或周放大到日期，选中某日的图柱或日期控件即可查看 24 小时分布图、当日歌曲排名和按时间排列的播放记录。选中某小时会同时筛选该小时的排名和记录，并显示 60 分钟分布；再选中某分钟即可查看该分钟内的准确记录。完整范围滑轨及外部期间、媒体条件保持不变，返回时恢复上一级、选择和滚动位置。每条记录的已知播放时间全部归入其记录时刻（JST，通常为播放结束时刻），不推测跨小时的连续播放。实际 0 ms、时间未知、无记录和观测范围外相互区分。可从当前范围跳转歌曲详情及单次播放详情，不按同名合并缺少标识的记录。

<details>
<summary>查看小时、分钟图表和准确播放记录</summary>

![合成收听日期的24小时图](../demo-day-hours.png)

![选中小时放大到分钟，选择12:34](../demo-day-minutes.png)

![准确的所选一分钟及已知/未知时长记录](../demo-day-selection.png)

![区分0毫秒和时长未知的合成时间顺序播放记录](../demo-day-records.png)

</details>

### 歌曲与播放记录详情

从历史、排行榜等页面打开歌曲详情，可以查看首次及最近一次播放、所选期间与全记录期间、时长、正时长记录、30 秒以上记录、不同播放日期、依据资料、保存／播放列表状态，以及月度和年度变化。对有 ID 的歌曲仅按其 URI 核对；没有 ID 时，即使精确匹配了名称等字段，也不代表是同一作品或录音。单次播放记录也可打开详情。只有存在有效的歌曲、艺人或专辑 ID 时才提供 Spotify 链接，只有用户点击时才打开对应官方网页，不会自动播放。

<details>
<summary>作品及播放记录详情示例</summary>

![匿名歌曲详情：记录范围、播放记录、30 秒以上、依据、保存及播放列表、作品 URI](../demo-detail.png)

</details>

### 年度回顾

在年份选择器下方可直接跳转至“官方 Wrapped”“历史记录统计”“本人补充”。官方 Wrapped、本人的确认记录与 Next 根据导入主历史计算的自然年度统计各自独立，其资料依据如下。

官方排名和数值不会被本人补充或推算结果覆盖。Spotify 官方的统计时间与规则可能与自然年不同（[2025 Wrapped 统计标准](https://newsroom.spotify.com/2025-12-03/how-your-wrapped-is-made/)）。没有名称的官方项目，如果带有排名、ID 或数值，将保留这些内容而不猜测名称。

- 仅当同一个 URI 对应唯一已导入的名称时，才显示本地核对的名称。
- Daylist 概念词仅在同一年度、同一概念 ID 且有唯一对应词时，作为**参考候选**展示，不当作官方曲风名称。
- 2025 年 Club 和 Role 的代码只有与 [Spotify 官方 2025 Wrapped 中心](https://newsroom.spotify.com/2025-wrapped/) 及 [官方 Club 说明](https://newsroom.spotify.com/2025-12-03/wrapped-clubs-overview/) 公布的名称在大小写和分隔符规范化后完全匹配时才显示对应名称；未确认代码或其他年份不推测。
- 本人补充保存在本地个人档案，可记录、编辑或移除，也可添加官方资料尚未提供的年份。关联官方排名时需要标识符一致。官方导出资料未包含的内容（包括本人根据官方界面截图填写的信息）均作为本人补充，不视为官方数值。

<details>
<summary>年度独立统计、官方 Wrapped 和本人补充示例</summary>

![匿名 2025 年示例：独立年度统计、官方摘要及测试用的本人补充曲风名称明确区分](../demo-year.png)

同一 URI 若对应多个记录名称，则保留排名、ID 及收听详情，不猜测其名称。测试用的本人补充中附有官方标识符的依据。

</details>

### 发掘

<details>
<summary>了解候选作品的理由</summary>

![深色主题发掘页面，匿名模拟 HTTP 429 后仍显示手动及已获取图片、来源、规则评分及依据](../demo-discovery.png)

此图为 0.2.1 新增的暂停行为示例。停止联网后仍可显示手动保存及已获取的图片。测试时缩短了等待时间；实际等待至少 60 秒，并取决于外部服务的要求或错误原因。

“未记录”仅表示在导入的记录中找不到匹配的播放，不表示用户从未听过该曲目。候选标记仅保存在该个人档案中。

</details>

### 技术数据

<details>
<summary>查看观测数与统计总数</summary>

![匿名按周的所选文件比特率 100% 构成图，选中点的依据、观测数、目标数、未记录及数值表](../demo-technical.png)

| 指标示例 | 单位和解读 |
| --- | --- |
| 文件选择及 Wi-Fi／移动网络设置 | 以 **kbps** 对比选择值和首选值等，设置值不代表实际听到的音质。 |
| 数据获取量 | Download 事件按路径或网络分类的 **MiB**（1 MiB = 1,048,576 B）。这是不同分类维度，不推算总网络流量或实际传输速率。 |
| 输出、设备、连接 | 分别显示报告的输出路径区间、主历史中的设备类别、连接方式和设备间传输结果的记录数。 |
| 质量与错误 | 耗时的单位为 **ms**；显示播放中断、重试、错误、严重错误标记等报告数量，不推断其原因。 |

构成比例图以相应事件类别的总数为分母，并将未记录项纳入 100% 的构成。比特率首选值与选择值、操作系统及路径等仅在同一事件内能够找到依据时才比较。若现有个人档案尚未导入新指标，则显示缺失状态；可按“更新现有个人档案”的方法补充。

“时间趋势”和“延迟和错误”支持在“技术数据粒度”切换按日、周、月（JST，周一开始）。图表响应日期筛选，但不受明细表搜索或分页影响；时序最多显示最近 200 个期间。从“图表数值和观测总数”查看值、观测数、目标数、缺失、最小值和最大值（可以横向滚动表格）。测得的零仍为零，没有分母的期间留空；比例图将缺失值计入未记录分类的分母。不会无依据地关联不同事件以推断实际音质、传输速率或故障原因。

</details>

## 在线专辑封面

**无需逐张准备封面图片。** 在线图片默认关闭。仅在希望使用的个人档案中启用“显示在线封面图片”，应用才会自动核对当前页面中的专辑，手动图片始终优先。

![图片详情及代表性封面来源；几何图形是测试用图片，不是外部获取的封面](../demo-artwork.png)

*图中的几何图形为测试绘制，并非外部服务提供的真实专辑封面。*

- **核对服务：** 将当前页面所需的**艺人名和专辑名**发送给 [MusicBrainz](https://musicbrainz.org/)。将匹配的作品组 ID 发送给 [Cover Art Archive](https://musicbrainz.org/doc/Cover_Art_Archive) 及提供图片的 Internet Archive，以获取封面。与一般网络连接一样，对方也会获知连接 IP 地址。
- **不会发送：** 原 ZIP、个人档案名称、Spotify ID 和认证信息、播放时间与次数、完整历史、手动选择的图片或音频。不会批量检索整个音乐库；同一专辑合并处理，每个显示页面最多依次查询 8 张专辑。MusicBrainz 请求频率每秒不超过 1 次。
- **来源和限制：** 从“来源”打开对应的 MusicBrainz 作品页面。图片只是作品的代表性封面，不保证与实际收听的国家、版本或再版封面相同。多个候选、未找到图片或连接失败时保留默认图标；已经尝试但失败，与根本没有发起查询是不同状态。
- **缓存和停止：** 自动获取的图片仅缓存于内存，有效期为 30 分钟，退出应用后清除。选择关闭会停止该个人档案的自动图片获取、显示，并移除其自动图片缓存；手动图片保留。已发送的查询无法撤回。图片权利归相应权利人所有，能够显示并不意味着获准转载。

### 在线获取暂停时

- **实际尝试错误：** 已发起查询，但由于连接错误等原因没有获取到图片。
- **未查询：** 后续查询已暂停，结果未知，并非表示该专辑没有图片。
- **未找到 / 待核对：** 已核对搜索结果，但未找到图片或作品身份不确定，无法显示。

遇到 HTTP 429、503、超时或连接失败时，暂停向外部服务发送获取请求。切换个人档案或页面，以及在同一存储位置重启应用，都会保留暂停状态。即使等待期限结束也不会自动重新发送，请在显示的期限过后手动点击**“重试”**。已缓存图片、手动图片和历史统计仍可用；选择**“显示 40 条统计结果”**可查看更多列表而不进行新图片查询。

**目前验证情况：** 对公开样例进行查询时，MusicBrainz 返回 HTTP 503 和 `X-RateLimit-Zone: global`，确认服务整体受到暂时限制。早期版本可能将尚未查询的专辑也计作失败；0.2.1 使用匿名模拟数据复现相同 503，验证了实际尝试错误 1 项、未查询 7 项的区分、暂停以及手动恢复。**尚未确认从实际服务成功取得封面图片。** 应用无法解除外部服务自身的使用限制。

<details>
<summary>辅助功能：使用、替换或移除自己的图片</summary>

点击歌曲或专辑缩略图，打开“图片详情”→“辅助设置 · 管理手动图片”→“选择图片”。**歌曲单独设置**优先于**按相同艺人和专辑名共享**的图片。如需区分同名但不同版本，选用歌曲单独设置；有专辑 ID 的项目可用“专辑专属”。识别信息不足的项目无法设置。

支持 PNG、JPEG、WebP 静态图片（不超过 8 MiB、每边不大于 6,000 px、总像素数不超过 1,200 万）。保持原始宽高比，转为长边不超过 360 px 的 PNG 并保存到该个人档案的数据库。不会保存原文件、文件名、路径或 EXIF 信息，也不会向外部发送手动图片。

“移除图片”仅删除应用内的设置，不修改原文件；不保证从数据库空闲区域或已有备份中彻底擦除数据。

</details>

## 隐私与存储

收听记录的统计和搜索在设备内完成，与可选的在线图片核对相互独立。公开源代码、发行版和本页面不包含用户的 Spotify ZIP、个人档案数据库、私人排行榜或图片，也不包含通过 API 获取的真实封面。应用不包含遥测或自行更新功能。

仅在项目有有效的歌曲、艺人或专辑 ID 且用户主动选择 Spotify 按钮时，才会在默认浏览器中打开对应官方网页。应用内不会获取或播放音频。

<details>
<summary>数据存储位置、备份、删除和便携运行</summary>

| 系统 | 默认数据文件夹 |
| --- | --- |
| Windows | `%LOCALAPPDATA%\local.listeningatlas.next` |
| macOS | `~/Library/Application Support/local.listeningatlas.next` |
| Linux | `${XDG_DATA_HOME:-~/.local/share}/local.listeningatlas.next` |

每个个人档案使用自己的 SQLite 数据库。此处并非加密保险库；共享电脑上还应使用独立的操作系统用户账户。备份时先退出应用，复制整个上述文件夹，不要仅复制应用正在使用中的数据库文件。

将可执行文件放在可写位置，并以 `--portable` 参数启动，会将个人档案资料保存在可执行文件旁的 `ListeningAtlasNext.Data/` 文件夹。WebView 缓存和显示设置有可能仍保留在系统位置。需要删除全部档案时，先退出应用，只删除**对应的 Next 专用数据文件夹**。不会影响原始 ZIP。

</details>

## 开发、验证和问题反馈

<details>
<summary>开发环境、构建与 CI</summary>

界面：**Svelte 5 / TypeScript / Vite**；图表：**Apache ECharts**；桌面应用：**Tauri 2 / Rust**；数据存储：**SQLite**。文件选择与统计由 Rust 负责。

### 代码库结构

| 位置 | 内容 |
| --- | --- |
| `src/` | 应用界面、图表和语言词典 |
| `src-tauri/` | 原生应用、本地存储和分析；所有应用图标及 [SVG 原稿](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/blob/main/src-tauri/icons/app-icon.svg) 均位于 `src-tauri/icons/` |
| `docs/` | 说明文档和匿名截图；各语言 README 位于 `docs/readme/` |
| `scripts/`、`tests/`、`.github/workflows/` | 构建和打包工具、合成数据回归测试及 CI |

根目录保留英文 README、.gitignore、依赖清单与锁定文件、HTML 入口、Rust 工具链及 Vite/Svelte/TypeScript 配置，使标准开发工具能够正常自动发现它们。

### 本地构建和测试

准备 [Tauri 在各系统的先决条件](https://v2.tauri.app/start/prerequisites/)、[固定的 Rust 工具链](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/blob/main/rust-toolchain.toml)、Node.js 24、pnpm 11.25.0，在代码库根目录执行：

```sh
pnpm install --frozen-lockfile
pnpm run check
pnpm run build
cargo test --manifest-path src-tauri/Cargo.toml --locked
pnpm exec tauri dev
```

发布构建分别执行 `node scripts/native-build.mjs portable`（Windows）、`node scripts/native-build.mjs app`（macOS）、`node scripts/native-build.mjs deb`（Linux）。可通过 [CI 配置](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/blob/main/.github/workflows/native-preview.yml) 和 [运行记录](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/actions/workflows/native-preview.yml) 查看三平台构建及匿名合成数据的验证范围。CI 通过不保证实体设备 GUI 运行、签名或公证。

</details>

<details>
<summary>Preview 7 的验证范围</summary>

[发行说明](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/tag/atlas-next-v0.5.0-preview.7) 记录了 Preview 7 的测试范围：Windows 原生匿名档案的 26 项主要 IPC 响应中 70,508 个已有值的对比、五语言切换及重启保留；Rust 单元测试 133 项通过、2 项本地限定测试默认跳过；匿名界面共 700 项条件的测试（新增 400 项、既有 300 项），另有独立正式 dist 的 400 项条件检查；同一提交的[三平台 CI 构建](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/actions/runs/51683511862)全部通过。Linux 还在匿名 Xvfb 虚拟显示环境中启动 25 秒，并验证空档案的 SQLite `quick_check`。macOS/Linux 实体 GUI、签名和公证的限制如上所述；在线服务真实封面获取仍未确认。

Preview 8 本地验证：Rust 常规测试 168 项通过（明确忽略 4 项），另行运行的 12 万行历史更新测试亦通过。5 种语言、5 种宽度共通过 950 项 UI 条件，独立编译版通过 300 项 UI 条件和 131 项额外操作，Studio 通过 25 项布局/语言条件及 90 个 PNG 案例。最终 Windows 原生版的 26 个旧 IPC 响应共 83,447 个数值保持一致；在隔离合成数据的真实文件对话框中验证了 ZIP 预览/应用、PNG、CSV、URI 列表保存及取消。公开测试和截图未使用个人记录或实际外部封面查询。确切的 CI 和分发包验证结果见 Preview 8 发布说明。

Preview 9 本地验证：Rust 常规测试 177 项通过（明确忽略 5 项），另行运行的匿名 12 万行历史更新测试及 Windows 原生 32 个旧 IPC 响应共 178,626 个值的完全一致性比较均通过。已验证合成闰日、小时和分钟区间、歌曲及单次播放详情、原缩放与选择恢复、5 种语言、重新启动及离线行为。Studio 通过 25 项布局/语言条件、90 个显示名称的 PNG 和 5 个匿名 PNG 验证默认显示名称、默认隐藏日期、可选匿名化和预览/保存一致性。最终独立 UI、CI 和分发包验证结果见 Preview 9 发布说明。 既有 950 项 UI 条件和新增 150 项日内详情条件通过；最终布局调整后再验证新增 150 项及既有时间轴/缩放重点 20 项，外部浏览器请求与页面异常均为 0。

Preview 10 本地验证：191 项 Rust 常规测试通过（明确忽略 6 项），另行的匿名 12 万行历史更新测试以及与 Preview 9 的 34 个未变动 Windows 原生 IPC 响应、220,274 个标量值对比均通过。已验证有意修改的播放列表响应、原名、同名不同 ID、空列表及名称缺失、搜索、五种语言、重启和离线行为。既有 1,100 项及新增 150 项匿名 UI 条件通过；最终独立 UI、CI 和分发包验证范围见发行说明。本次恢复功能的最终原生文件选取确认及取消尚未验证，匿名模拟界面和 Rust 事务恢复测试通过。

</details>

<details>
<summary>许可证、已知限制及问题反馈</summary>

- Next 是独立于原 Listening Atlas 的新项目。参考了旧版的显示与使用体验，代码及资源均独立实现，无需覆盖旧版或迁移其数据。它不是 Spotify 官方应用。
- 每个发布 ZIP 包含依赖库的许可证通知 `THIRD_PARTY_NOTICES.txt`。该通知不规定 Next 本体的再利用许可条件。
- 如导出数据不含相关项目，年度回顾、发掘和技术数据就无法展示对应内容。缺失值不等于零或低评价。
- [反馈问题](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/issues) 时请提供操作系统、应用版本和复现步骤。**请勿附上私人 ZIP、数据库、原始日志、历史记录或含有私人名称的截图。**

</details>

[发行版本及更新历史](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases)　·　[在 GitHub 阅读完整 README](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/blob/main/docs/readme/README.zh-CN.md)
