import type {Locale} from '../i18n';

/** Strings are local and used by both the editor and independently localized cards. */
const rows = {
  "title": [
    "Atlas Studio",
    "Atlas Studio",
    "Atlas Studio",
    "Atlas Studio",
    "Atlas Studio"
  ],
  "intro": [
    "記録から、自分だけの一枚を。端末内でデザインしてPNGに保存できます。",
    "Turn your listening history into a card. Design it and save a PNG on this device.",
    "把聆听记录变成专属卡片。在设备上设计并保存 PNG。",
    "將聆聽記錄化為專屬卡片。在裝置上設計並儲存 PNG。",
    "청취 기록을 나만의 한 장으로. 기기에서 디자인하고 PNG로 저장하세요."
  ],
  "step1": [
    "01 · 集計範囲",
    "01 · Data range",
    "01 · 统计范围",
    "01 · 統計範圍",
    "01 · 집계 범위"
  ],
  "step2": [
    "02 · カードをデザイン",
    "02 · Design your card",
    "02 · 设计卡片",
    "02 · 設計卡片",
    "02 · 카드 디자인"
  ],
  "step3": [
    "03 · 保存前に確認",
    "03 · Check before saving",
    "03 · 保存前确认",
    "03 · 儲存前確認",
    "03 · 저장 전 확인"
  ],
  "period": [
    "期間（JST）",
    "Period (JST)",
    "时段（JST）",
    "期間（JST）",
    "기간(JST)"
  ],
  "current": [
    "元の画面の期間",
    "Period from previous view",
    "原页面的时段",
    "原畫面的期間",
    "이전 화면의 기간"
  ],
  "last7": [
    "記録末尾から7日",
    "7 days ending at last record",
    "截至末条记录的7天",
    "截至末筆記錄的7天",
    "마지막 기록까지 7일"
  ],
  "last30": [
    "記録末尾から30日",
    "30 days ending at last record",
    "截至末条记录的30天",
    "截至末筆記錄的30天",
    "마지막 기록까지 30일"
  ],
  "last90": [
    "記録末尾から90日",
    "90 days ending at last record",
    "截至末条记录的90天",
    "截至末筆記錄的90天",
    "마지막 기록까지 90일"
  ],
  "year": [
    "暦年を選ぶ",
    "Calendar year",
    "选择日历年",
    "選擇曆年",
    "달력 연도"
  ],
  "month": [
    "暦月を選ぶ",
    "Calendar month",
    "选择日历月",
    "選擇曆月",
    "달력 월"
  ],
  "custom": [
    "任意期間",
    "Custom dates",
    "自定义日期",
    "自訂日期",
    "직접 기간 선택"
  ],
  "all": [
    "記録全域",
    "All recorded history",
    "全部记录",
    "全部記錄",
    "전체 기록 범위"
  ],
  "from": [
    "開始日",
    "Start date",
    "开始日期",
    "起始日期",
    "시작일"
  ],
  "to": [
    "終了日",
    "End date",
    "结束日期",
    "結束日期",
    "종료일"
  ],
  "anchor": [
    "7・30・90日は今日ではなく最終記録日を終点とする暦日数です。",
    "The 7/30/90-day options end on the latest recorded date, not today.",
    "7/30/90 天以末条记录日期为结束日，而非今天。",
    "7/30/90 天以末筆記錄日期為結束日，而非今天。",
    "7·30·90일은 오늘이 아니라 마지막 기록일을 기준으로 계산한 달력 날짜입니다."
  ],
  "available": [
    "観測された記録範囲",
    "Observed history range",
    "已记录的范围",
    "已記錄的範圍",
    "관측된 기록 범위"
  ],
  "requested": [
    "集計対象期間",
    "Requested period",
    "统计时段",
    "統計期間",
    "집계 대상 기간"
  ],
  "noCoverage": [
    "観測範囲なし",
    "No observed range",
    "没有记录范围",
    "沒有記錄範圍",
    "관측 범위 없음"
  ],
  "openStart": [
    "開始指定なし",
    "No start limit",
    "不限制开始日",
    "不限制起始日",
    "시작일 제한 없음"
  ],
  "openEnd": [
    "終了指定なし",
    "No end limit",
    "不限制结束日",
    "不限制結束日",
    "종료일 제한 없음"
  ],
  "media": [
    "メディア",
    "Media",
    "媒体",
    "媒體",
    "미디어"
  ],
  "music": [
    "音楽",
    "Music",
    "音乐",
    "音樂",
    "음악"
  ],
  "allMedia": [
    "すべての種類",
    "All media",
    "全部媒体",
    "全部媒體",
    "모든 유형"
  ],
  "podcast": [
    "ポッドキャスト",
    "Podcasts",
    "播客",
    "Podcast",
    "팟캐스트"
  ],
  "audiobook": [
    "オーディオブック",
    "Audiobooks",
    "有声书",
    "有聲書",
    "오디오북"
  ],
  "video": [
    "動画",
    "Video",
    "视频",
    "影片",
    "동영상"
  ],
  "unknownMedia": [
    "種類不明",
    "Unknown media",
    "类型未知",
    "類型不明",
    "유형 미상"
  ],
  "card": [
    "カードの種類",
    "Card style",
    "卡片样式",
    "卡片樣式",
    "카드 스타일"
  ],
  "receipt": [
    "聴取レシート",
    "Listening receipt",
    "聆听小票",
    "聆聽收據",
    "청취 영수증"
  ],
  "receiptDesc": [
    "期間の合計とトップランキング",
    "Totals and top ranks for the period",
    "时段合计与排行榜",
    "期間合計與排行榜",
    "기간 합계와 상위 순위"
  ],
  "fan": [
    "推しカード",
    "Favorite spotlight",
    "最爱聚光灯",
    "最愛聚光燈",
    "최애 스포트라이트"
  ],
  "fanDesc": [
    "1位の作品・名義・盤を大きく",
    "Put your top-ranked title, creator or album in focus",
    "突出排名第一的作品、创作者或专辑",
    "突顯排名第一的作品、創作者或專輯",
    "1위 작품·아티스트·앨범을 크게"
  ],
  "wall": [
    "記録ウォール",
    "Listening wall",
    "聆听记录墙",
    "聆聽記錄牆",
    "청취 기록 모아보기"
  ],
  "wallDesc": [
    "月間や選択期間の指標をタイルに",
    "A grid of metrics for a month or any period",
    "月度或任意时段的指标网格",
    "月度或任意期間的統計方格",
    "한 달 또는 선택 기간의 지표를 타일로"
  ],
  "metric": [
    "集計・順位の基準",
    "Metric for totals & ranking",
    "统计与排名指标",
    "統計與排名指標",
    "합계·순위 기준"
  ],
  "time": [
    "記録時間",
    "Recorded duration",
    "记录时长",
    "記錄時長",
    "기록 시간"
  ],
  "plays": [
    "正の再生（>0ms）",
    "Plays >0 ms",
    "正时长播放（>0ms）",
    "正時長播放（>0ms）",
    "0ms 초과 재생"
  ],
  "plays30": [
    "30秒以上の記録",
    "Records ≥30 s",
    "记录 ≥30 秒",
    "記錄 ≥30 秒",
    "30초 이상 기록"
  ],
  "group": [
    "上位の分類",
    "Rank by",
    "排行榜分类",
    "排行榜分類",
    "상위 항목 분류"
  ],
  "track": [
    "作品・曲",
    "Titles / tracks",
    "作品 / 曲目",
    "作品／曲目",
    "작품·곡"
  ],
  "artist": [
    "名義・作者",
    "Artists / creators",
    "艺人 / 创作者",
    "藝人／創作者",
    "아티스트·제작자"
  ],
  "album": [
    "アルバム",
    "Albums",
    "专辑",
    "專輯",
    "앨범"
  ],
  "trackOne": [
    "作品",
    "Title",
    "作品",
    "作品",
    "작품"
  ],
  "artistOne": [
    "名義",
    "Creator",
    "创作者",
    "創作者",
    "아티스트"
  ],
  "albumOne": [
    "アルバム",
    "Album",
    "专辑",
    "專輯",
    "앨범"
  ],
  "rankHeader": [
    "上位 {count} 件",
    "TOP {count}",
    "前 {count} 名",
    "前 {count} 名",
    "상위 {count}개"
  ],
  "topCount": [
    "上位の表示件数",
    "Number of ranked items",
    "显示排名数量",
    "顯示排名數量",
    "표시할 상위 항목 수"
  ],
  "ratio": [
    "フォーマット",
    "Format",
    "格式",
    "格式",
    "형식"
  ],
  "square": [
    "正方形",
    "Square",
    "正方形",
    "正方形",
    "정사각형"
  ],
  "story": [
    "ストーリー",
    "Story",
    "竖版故事",
    "直式限動",
    "스토리"
  ],
  "wide": [
    "横長",
    "Landscape",
    "横版",
    "橫式",
    "가로형"
  ],
  "theme": [
    "カードの色",
    "Card colors",
    "卡片配色",
    "卡片配色",
    "카드 색상"
  ],
  "light": [
    "ライト",
    "Light",
    "浅色",
    "淺色",
    "라이트"
  ],
  "dark": [
    "ダーク",
    "Dark",
    "深色",
    "深色",
    "다크"
  ],
  "language": [
    "画像の言語",
    "Card language",
    "卡片语言",
    "卡片語言",
    "이미지 언어"
  ],
  "follow": [
    "アプリの言語に合わせる",
    "Follow app language",
    "跟随应用语言",
    "跟隨應用程式語言",
    "앱 언어 따르기"
  ],
  "privacy": [
    "画像に含める情報",
    "What goes into the image",
    "图片包含的信息",
    "圖片包含的資訊",
    "이미지에 넣을 정보"
  ],
  "showNames": [
    "作品・名義・盤の実名を表示",
    "Show recorded title, creator or album names",
    "显示原记录的作品、创作者或专辑名称",
    "顯示原記錄的作品、創作者或專輯名稱",
    "기록된 제목·아티스트·앨범 이름 표시"
  ],
  "namesOff": [
    "名称は順位番号付きの仮名に置き換えます。",
    "Names are replaced with numbered placeholders.",
    "名称将替换为带编号的占位名称。",
    "名稱將替換為帶編號的預留名稱。",
    "이름은 순위 번호가 붙은 대체 이름으로 바뀝니다."
  ],
  "showDates": [
    "選択した期間の日付を表示",
    "Include selected period dates",
    "显示所选时段的日期",
    "顯示所選期間的日期",
    "선택 기간의 날짜 표시"
  ],
  "datesOff": [
    "日付は入れず、選択期間とだけ表示します。",
    "The image says “Selected period” without dates.",
    "图片仅显示“所选时段”，不含日期。",
    "圖片僅顯示「所選期間」，不含日期。",
    "이미지에는 날짜 없이 ‘선택 기간’이라고만 표시합니다."
  ],
  "included": [
    "常に含む：選択した指標・順位・値・集計元・メディア種類・JST・観測範囲内の日数・欠測の注記。",
    "Always included: chosen metrics, ranks, values, source, media type, JST, observed-range day count and missing-data note.",
    "始终包含：所选指标、排名、数值、数据来源、媒体类型、JST、观测范围内天数与缺失说明。",
    "固定包含：所選指標、排名、數值、資料來源、媒體類型、JST、觀測範圍內天數與缺失說明。",
    "항상 포함: 선택 지표·순위·수치·집계 출처·미디어 유형·JST·관측 범위 내 일수·누락 안내."
  ],
  "never": [
    "別項目としては含めない：プロフィール名、詳細時刻、位置・IP、端末、パス、ID、生ログ、ジャケット。",
    "Never embedded as fields: profile name, event timestamps, location/IP, device, paths, IDs, raw logs or cover art.",
    "不作为字段嵌入：个人资料名、详细时间戳、位置/IP、设备、路径、ID、原始日志或封面。",
    "不以欄位嵌入：個人檔案名稱、詳細時間戳記、位置/IP、裝置、路徑、ID、原始記錄或封面。",
    "별도 항목으로 포함하지 않음: 프로필명, 상세 시각, 위치/IP, 기기, 경로, ID, 원본 로그, 커버 아트."
  ],
  "privacyWarn": [
    "名称の原文に個人情報が含まれる場合があります。名称や日付を隠しても、値や組み合わせから本人が推測されることがあり、匿名性は保証しません。共有前に確認してください。",
    "Recorded names may contain personal information. Hiding names and dates does not guarantee anonymity: patterns or values may identify you. Review before sharing.",
    "原记录名称可能包含个人信息。隐藏名称与日期不代表完全匿名：数值或组合仍可能暴露身份。分享前请核对。",
    "原記錄名稱可能包含個人資訊。隱藏名稱與日期不代表完全匿名：數值或組合仍可能透露身分。分享前請檢查。",
    "기록된 이름에 개인정보가 들어 있을 수 있습니다. 이름과 날짜를 숨겨도 수치나 조합으로 본인을 추정할 수 있어 익명성을 보장하지 않습니다. 공유 전에 확인하세요."
  ],
  "localOnly": [
    "PNGは選択した保存先に保存します。アプリによる外部送信や自動投稿はありません。OSの同期フォルダやネットワークフォルダは別途ご確認ください。",
    "Save the PNG to a destination you choose. The app does not send or post it automatically; check whether the OS syncs or shares that folder.",
    "将 PNG 保存到您选择的位置。应用不会自动外发或发布；请确认系统是否同步或共享该文件夹。",
    "將 PNG 儲存到您選擇的位置。應用程式不會自動外傳或發佈；請確認系統是否同步或共用該資料夾。",
    "PNG를 선택한 위치에 저장합니다. 앱에서 자동 전송하거나 게시하지 않으며, OS가 해당 폴더를 동기화하거나 공유하는지 확인하세요."
  ],
  "save": [
    "PNGを保存…",
    "Save PNG…",
    "保存 PNG…",
    "儲存 PNG…",
    "PNG 저장…"
  ],
  "saving": [
    "保存中…",
    "Saving…",
    "正在保存…",
    "儲存中…",
    "저장 중…"
  ],
  "saved": [
    "PNGを保存しました。",
    "PNG saved.",
    "PNG 已保存。",
    "PNG 已儲存。",
    "PNG를 저장했습니다."
  ],
  "cancelled": [
    "保存をキャンセルしました。",
    "Save canceled.",
    "已取消保存。",
    "已取消儲存。",
    "저장을 취소했습니다."
  ],
  "saveError": [
    "PNGを保存できませんでした。別の新しいファイル名・保存先を選んでください。",
    "Could not save the PNG. Choose a new filename or another destination.",
    "无法保存 PNG。请选择新的文件名或其他保存位置。",
    "無法儲存 PNG。請選擇新的檔案名稱或其他儲存位置。",
    "PNG를 저장하지 못했습니다. 새 파일 이름이나 다른 저장 위치를 선택하세요."
  ],
  "loadError": [
    "集計を読み込めませんでした。",
    "Could not load the summary.",
    "无法加载统计。",
    "無法載入統計。",
    "집계를 불러오지 못했습니다."
  ],
  "retry": [
    "再試行",
    "Try again",
    "重试",
    "重試",
    "다시 시도"
  ],
  "loading": [
    "端末内の記録を集計中…",
    "Summarizing records locally…",
    "正在本地统计记录…",
    "正在本機統計記錄…",
    "기기 내 기록 집계 중…"
  ],
  "selectProfile": [
    "記録のあるプロフィールを選択してください。",
    "Select a profile with imported history.",
    "请选择已导入历史记录的个人资料。",
    "請選擇已匯入歷史記錄的個人檔案。",
    "기록을 가져온 프로필을 선택하세요."
  ],
  "invalidDates": [
    "開始日と終了日を正しく指定してください。",
    "Enter valid dates in chronological order.",
    "请按时间顺序输入有效日期。",
    "請按時間順序輸入有效日期。",
    "시작일과 종료일을 올바른 순서로 입력하세요."
  ],
  "empty": [
    "選択条件に該当する記録がありません。",
    "No records match the selected criteria.",
    "没有符合所选条件的记录。",
    "沒有符合所選條件的記錄。",
    "선택 조건에 맞는 기록이 없습니다."
  ],
  "noRanks": [
    "順位の対象になる記録なし",
    "No qualifying ranked items",
    "没有符合排名条件的记录",
    "沒有符合排行條件的記錄",
    "순위 조건을 충족하는 기록 없음"
  ],
  "unknown": [
    "不明",
    "Unknown",
    "未知",
    "不明",
    "알 수 없음"
  ],
  "selected": [
    "選択期間",
    "Selected period",
    "所选时段",
    "所選期間",
    "선택 기간"
  ],
  "sourceExtended": [
    "長期履歴",
    "Extended history",
    "扩展播放历史",
    "延伸播放記錄",
    "확장 재생 기록"
  ],
  "sourceAccount": [
    "通常履歴",
    "Account history",
    "账号播放历史",
    "帳號播放記錄",
    "계정 재생 기록"
  ],
  "sourceUnknown": [
    "集計元不明",
    "Source unknown",
    "数据来源未知",
    "資料來源不明",
    "집계 출처 미상"
  ],
  "sourceLabel": [
    "集計元：{source}",
    "Source: {source}",
    "来源：{source}",
    "來源：{source}",
    "집계 출처: {source}"
  ],
  "knownOnly": [
    "記録値のみ・公式Wrappedではありません",
    "Recorded values only · Not official Wrapped",
    "仅基于记录值 · 非官方 Wrapped",
    "僅根據記錄值 · 非官方 Wrapped",
    "기록값 기준 · 공식 Wrapped가 아님"
  ],
  "missing": [
    "時間不明 {missing}/{events} 件（合計・順位から除外）",
    "Missing duration: {missing}/{events} records (excluded)",
    "时长缺失：{missing}/{events} 条（不计入）",
    "時長缺失：{missing}/{events} 筆（不計入）",
    "시간 누락 {missing}/{events}건 (합계·순위에서 제외)"
  ],
  "days": [
    "再生した日（>0ms）",
    "Active days (>0 ms)",
    "播放天数（>0ms）",
    "播放天數（>0ms）",
    "재생한 날(>0ms)"
  ],
  "events": [
    "履歴記録",
    "History records",
    "历史记录数",
    "歷史記錄數",
    "기록 건수"
  ],
  "zero": [
    "0msの記録",
    "0 ms records",
    "0ms 记录",
    "0ms 記錄",
    "0ms 기록"
  ],
  "unique": [
    "異なる{group}",
    "Distinct {group}",
    "不同{group}",
    "不同{group}",
    "서로 다른 {group}"
  ],
  "anonLabel": [
    "{group} {rank}",
    "{group} {rank}",
    "{group} {rank}",
    "{group} {rank}",
    "{group} {rank}"
  ],
  "number1": [
    "1位",
    "NO. 1",
    "第 1 名",
    "第 1 名",
    "1위"
  ],
  "durationHM": [
    "{h}時間 {m}分",
    "{h} h {m} m",
    "{h} 小时 {m} 分钟",
    "{h} 小時 {m} 分鐘",
    "{h}시간 {m}분"
  ],
  "durationMS": [
    "{m}分 {s}秒",
    "{m} m {s} s",
    "{m} 分 {s} 秒",
    "{m} 分 {s} 秒",
    "{m}분 {s}초"
  ],
  "durationS": [
    "{s}秒",
    "{s} s",
    "{s} 秒",
    "{s} 秒",
    "{s}초"
  ],
  "subSecond": [
    "1秒未満",
    "<1 s",
    "小于 1 秒",
    "小於 1 秒",
    "1초 미만"
  ],
  "preview": [
    "PNGプレビュー",
    "PNG preview",
    "PNG 预览",
    "PNG 預覽",
    "PNG 미리보기"
  ],
  "previewNote": [
    "このプレビューと同じ内容で保存されます。長い名称は一部省略されます。",
    "The exported image matches this preview. Long names may be shortened.",
    "导出的图片与此预览一致。较长名称可能被截短。",
    "匯出的圖片與此預覽相同。過長名稱可能會截短。",
    "미리보기와 동일한 내용으로 저장됩니다. 긴 이름은 일부 생략될 수 있습니다."
  ],
  "renderError": [
    "プレビュー画像を作成できませんでした。",
    "Could not render the preview image.",
    "无法生成预览图片。",
    "無法產生預覽圖片。",
    "미리보기 이미지를 만들지 못했습니다."
  ],
  "cardTotal": [
    "選択期間の合計",
    "Period total",
    "时段合计",
    "期間合計",
    "선택 기간 합계"
  ],
  "rankNote": [
    "同率の表示順は集計の安定順です。",
    "Ties use the ranking's stable sort order.",
    "并列项按固定排序规则显示。",
    "並列項依固定排序規則顯示。",
    "동률 항목은 집계의 안정적인 정렬 순서를 따릅니다."
  ],
  "historyOnly": [
    "長期・通常履歴を二重加算しません。記録時刻基準（JST）です。",
    "Primary history only, without double-counting sources. Dates use recorded timestamps (JST).",
    "仅统计主历史记录，不重复累加来源。按记录时间（JST）统计。",
    "僅統計主要歷史記錄，不重複加總來源。依記錄時間（JST）統計。",
    "주 이력만 집계하며 출처를 중복 합산하지 않습니다. 기록 시각(JST)을 기준으로 합니다."
  ],
  "coverageNote": [
    "観測範囲内 {covered}/{days} 暦日（全記録を保証しない）",
    "Within observed range: {covered}/{days} calendar days (not complete coverage)",
    "观测范围内：{covered}/{days} 个日历日（不保证记录完整）",
    "觀測範圍內：{covered}/{days} 個曆日（不保證記錄完整）",
    "관측 범위 내 {covered}/{days}일 (모든 기록을 보장하지 않음)"
  ],
  "saveNamesHidden": [
    "名称：仮名",
    "Names: placeholders",
    "名称：占位名",
    "名稱：預留名稱",
    "이름: 대체 이름"
  ],
  "saveNamesShown": [
    "名称：記録の実名",
    "Names: recorded names",
    "名称：原记录名称",
    "名稱：原記錄名稱",
    "이름: 기록된 이름"
  ],
  "saveDatesHidden": [
    "日付：非表示",
    "Dates: hidden",
    "日期：隐藏",
    "日期：隱藏",
    "날짜: 숨김"
  ],
  "saveDatesShown": [
    "日付：選択期間",
    "Dates: selected period",
    "日期：所选时段",
    "日期：所選期間",
    "날짜: 선택 기간"
  ],
  "identityNote": [
    "作品は識別子優先、名義は同名を区別できず、盤は名義と盤名の組み合わせで集計します。",
    "Titles use recorded identifiers when available. Identical creator names cannot be distinguished; albums are grouped with creator names.",
    "作品优先按已有标识符统计。同名创作者无法区分；专辑按专辑名与创作者组合统计。",
    "作品優先依已有識別碼統計。同名創作者無法區分；專輯依專輯名與創作者組合統計。",
    "작품은 기록된 식별자 우선으로 집계합니다. 같은 이름의 아티스트는 구분할 수 없으며, 앨범은 아티스트와 앨범 이름 조합으로 집계합니다."
  ],
  "uniqueTrack": [
    "異なる作品",
    "Distinct titles",
    "不同作品",
    "不同作品",
    "서로 다른 작품"
  ],
  "uniqueArtist": [
    "異なる名義",
    "Distinct creators",
    "不同创作者",
    "不同創作者",
    "서로 다른 아티스트"
  ],
  "uniqueAlbum": [
    "異なる盤",
    "Distinct albums",
    "不同专辑",
    "不同專輯",
    "서로 다른 앨범"
  ],
  "namesOn": [
    "既定で記録された名称を表示します。共有前に必要ならオフにしてください。",
    "Recorded names are shown by default. Turn this off to hide them before sharing.",
    "默认显示原记录名称。分享前可关闭此选项以隐藏名称。",
    "預設顯示原記錄名稱。分享前可關閉此選項以隱藏名稱。",
    "기본적으로 기록된 이름을 표시합니다. 공유 전에 숨기려면 이 옵션을 끄세요."
  ],
  "privacyControlsHelp": [
    "名称と期間の日付は、プレビュー上のチェックで切り替えられます。",
    "Use the checkboxes above the preview to choose whether names and dates appear.",
    "使用预览上方的复选框选择是否显示名称与日期。",
    "使用預覽上方的核取方塊選擇是否顯示名稱與日期。",
    "미리보기 위 체크 상자에서 이름과 날짜 표시 여부를 선택할 수 있습니다."
  ]
} as const;
export type StudioKey=keyof typeof rows;
const langIndex:Record<Locale,number>={ja:0,en:1,'zh-CN':2,'zh-TW':3,ko:4};
export const studioText=(locale:Locale,key:StudioKey,params:Record<string,string|number>={})=>rows[key][langIndex[locale]].replace(/\{(\w+)\}/g,(_,name)=>String(params[name]??''));
export const studioLocales=Object.keys(langIndex) as Locale[];
export const studioLanguageNames:Record<Locale,string>={ja:'日本語',en:'English','zh-CN':'简体中文','zh-TW':'繁體中文',ko:'한국어'};
export const studioIntl=(locale:Locale)=>({'ja':'ja-JP','en':'en-US','zh-CN':'zh-CN','zh-TW':'zh-TW','ko':'ko-KR'}[locale]);
