// Generated text for intraday playback details. Imported metadata stays raw.
export default {
  "ja": {
    "data.day_detail.note": "主履歴（長期履歴優先、通常履歴と非加算）を日本時間の記録終了時刻で日・時間・分へ割り当てます。再生時間はその記録の既知時間の合計です。開始時刻や実際の連続再生区間を推定せず、日またぎ・時またぎ・分またぎの時間を分割しません。0ms、時間不明、記録なし、観測範囲外を区別します。観測範囲は最初と最後の主履歴記録の間であり、連続的なログ取得を保証しません。曲別の集計は正規URI一致のみ、URIがない記録は件別に表示し再生記録詳細へ移動します。",
    "data.day_detail.identity.uri": "正規URI一致",
    "data.day_detail.identity.event": "記録単位（URIなし・不明）",
    "data.day_detail.identity_label": "識別根拠",
    "data.error.jstTimeRange": "時刻範囲は日本時間（YYYY-MM-DD HH:MM:SS）で開始・終了を両方指定し、開始を終了より前にしてください。",
    "data.day_detail.error.boundary": "日内の暦境界を計算できません。",
    "data.day_detail.error.date_required": "日内明細の日付を指定してください。",
    "data.day_detail.error.date_outside": "選択日は現在の表示範囲外です。",
    "data.day_detail.error.hour": "時間帯は0〜23時で指定してください。",
    "data.day_detail.error.minute": "分は時間帯を選択して0〜59分で指定してください。",
    "data.day_detail.error.track_page": "曲一覧のページ位置が不正です。",
  },
  "en": {
    "data.day_detail.note": "Primary history (extended history takes priority; account history is not added) is grouped by the recorded end timestamp in JST, by day, hour and minute. Listening time is the sum of known recorded durations. Start times and actual continuous playback intervals are not inferred, and durations spanning days, hours or minutes are not split. Measured 0 ms, unknown duration, no records and dates outside coverage are distinct. Coverage is the span between the first and last primary-history records, not proof of continuous logging. Works are grouped only by matching valid URIs. Records without a valid URI are shown individually and link to playback-record details.",
    "data.day_detail.identity.uri": "Valid URI match",
    "data.day_detail.identity.event": "Individual record (missing or unknown URI)",
    "data.day_detail.identity_label": "Identity evidence",
    "data.error.jstTimeRange": "Specify both time boundaries in JST (YYYY-MM-DD HH:MM:SS), with the start strictly before the end.",
    "data.day_detail.error.boundary": "Unable to calculate the intraday calendar boundary.",
    "data.day_detail.error.date_required": "Select a date for intraday details.",
    "data.day_detail.error.date_outside": "The selected date is outside the current range.",
    "data.day_detail.error.hour": "Choose an hour from 0 to 23.",
    "data.day_detail.error.minute": "Select an hour and a minute from 0 to 59.",
    "data.day_detail.error.track_page": "Invalid track-list page position.",
  },
  "zh-CN": {
    "data.day_detail.note": "按日本时间的记录结束时间，将主历史（长期历史优先，不与普通历史相加）划分为日、小时和分钟。播放时长为记录中已知时长的总和。不推测开始时间或实际连续播放区间，不拆分跨日、跨小时或跨分钟的时长。实测 0 ms、时长未知、无记录和观测范围外分别处理。观测范围是主历史最早和最晚记录之间的时间，并不保证连续记录。作品仅按有效 URI 完全匹配分组。无有效 URI 的记录单独显示，并链接至播放记录详情。",
    "data.day_detail.identity.uri": "有效 URI 匹配",
    "data.day_detail.identity.event": "单条记录（URI 缺失或未知）",
    "data.day_detail.identity_label": "识别依据",
    "data.error.jstTimeRange": "请以日本时间（YYYY-MM-DD HH:MM:SS）同时指定两个时间边界，并确保开始早于结束。",
    "data.day_detail.error.boundary": "无法计算日内日历边界。",
    "data.day_detail.error.date_required": "请为日内详情指定日期。",
    "data.day_detail.error.date_outside": "所选日期超出当前显示范围。",
    "data.day_detail.error.hour": "请选择 0 至 23 时。",
    "data.day_detail.error.minute": "请先选择小时，再选择 0 至 59 分。",
    "data.day_detail.error.track_page": "曲目列表页面位置无效。",
  },
  "zh-TW": {
    "data.day_detail.note": "依日本時間的記錄結束時間，將主要歷史（長期歷史優先，不與一般歷史相加）劃分為日、小時與分鐘。播放時間為記錄中已知時間的總和。不推測開始時間或實際連續播放區間，不分割跨日、跨小時或跨分鐘的時間。實測 0 ms、時間未知、無記錄與觀測範圍外分別處理。觀測範圍是主要歷史最早與最晚記錄之間的時間，並不保證連續記錄。作品僅依有效 URI 完全符合分組。無有效 URI 的記錄單獨顯示，並連結至播放記錄詳細資料。",
    "data.day_detail.identity.uri": "有效 URI 符合",
    "data.day_detail.identity.event": "單筆記錄（URI 缺失或未知）",
    "data.day_detail.identity_label": "識別依據",
    "data.error.jstTimeRange": "請以日本時間（YYYY-MM-DD HH:MM:SS）同時指定兩個時間邊界，並確保開始早於結束。",
    "data.day_detail.error.boundary": "無法計算日內日曆邊界。",
    "data.day_detail.error.date_required": "請為日內詳細資料指定日期。",
    "data.day_detail.error.date_outside": "選取日期超出目前顯示範圍。",
    "data.day_detail.error.hour": "請選擇 0 至 23 時。",
    "data.day_detail.error.minute": "請先選擇小時，再選擇 0 至 59 分。",
    "data.day_detail.error.track_page": "歌曲清單頁面位置無效。",
  },
  "ko": {
    "data.day_detail.note": "주 기록(장기 기록 우선, 일반 기록과 합산하지 않음)을 일본 표준시의 기록 종료 시각에 따라 일·시간·분으로 나눕니다. 재생 시간은 알려진 기록 시간의 합계입니다. 시작 시각이나 실제 연속 재생 구간을 추정하지 않으며 날짜·시간·분을 넘긴 시간을 분할하지 않습니다. 실측 0ms, 시간 불명, 기록 없음, 관측 범위 밖을 구분합니다. 관측 범위는 주 기록의 처음과 마지막 사이이며 연속 로그 수집을 보장하지 않습니다. 작품은 유효한 URI가 일치할 때만 집계합니다. 유효한 URI가 없는 기록은 건별로 표시하고 재생 기록 상세로 이동합니다.",
    "data.day_detail.identity.uri": "유효 URI 일치",
    "data.day_detail.identity.event": "기록 단위(URI 없음·불명)",
    "data.day_detail.identity_label": "식별 근거",
    "data.error.jstTimeRange": "일본 표준시(YYYY-MM-DD HH:MM:SS)로 시작과 종료를 모두 지정하고 시작이 종료보다 앞서도록 하세요.",
    "data.day_detail.error.boundary": "일내 달력 경계를 계산할 수 없습니다.",
    "data.day_detail.error.date_required": "일내 상세의 날짜를 지정하세요.",
    "data.day_detail.error.date_outside": "선택한 날짜가 현재 표시 범위 밖에 있습니다.",
    "data.day_detail.error.hour": "시간대를 0~23시로 지정하세요.",
    "data.day_detail.error.minute": "시간대를 선택한 뒤 분을 0~59분으로 지정하세요.",
    "data.day_detail.error.track_page": "곡 목록 페이지 위치가 잘못되었습니다.",
  },
};

const exactErrors: Record<string,string> = {
  "日内の暦境界を計算できません。": "data.day_detail.error.boundary",
  "日内明細の日付を指定してください。": "data.day_detail.error.date_required",
  "選択日は現在の表示範囲外です。": "data.day_detail.error.date_outside",
  "時間帯は0〜23時で指定してください。": "data.day_detail.error.hour",
  "分は時間帯を選択して0〜59分で指定してください。": "data.day_detail.error.minute",
  "曲一覧のページ位置が不正です。": "data.day_detail.error.track_page",
};
export function dayDetailErrorDescriptor(raw:unknown):{key:string}|undefined {
  const s=typeof raw==="string"?raw:raw instanceof Error?raw.message:undefined;
  if(s==="data.error.jstTimeRange")return {key:s};
  return s && Object.prototype.hasOwnProperty.call(exactErrors,s) ? {key:exactErrors[s]} : undefined;
}
