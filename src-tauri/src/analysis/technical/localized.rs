//! Localization metadata for presentation-only fields in technical and discovery views.
//! Original strings remain Japanese fallbacks; raw track metadata is never translated.
use serde_json::{json, Value};
fn key_for(s: &str) -> Option<&'static str> {
    Some(match s{
       "CDN URL解決所要時間" => "data.tech.cdnResolve",
       "CDN 取得量" => "data.tech.cdnBytes",
       "Downloadの回線別取得量" => "data.tech.downloadNetwork",
       "Downloadの経路別取得量" => "data.tech.downloadOrigin",
       "Spotify AP 取得量" => "data.tech.apBytes",
       "Wi-Fi 回線での取得量" => "data.tech.wifiBytes",
       "Wi-Fi 有効な希望設定" => "data.tech.wifiEffective",
       "Wi-Fi 設定モード" => "data.tech.wifiMode",
       "Wi-Fi 選択設定" => "data.tech.wifiSelected",
       "Wi-Fiの希望・選択設定" => "data.tech.wifiComparison",
       "Wi-Fi設定モードの構成推移" => "data.tech.wifiModeTrend",
       "その他（匿名分類）" => "data.tech.otherAnonymous",
       "キャッシュ取得量" => "data.tech.cacheBytes",
       "スピーカー" => "data.tech.speaker",
       "ダウンロード・CDN URL解決の所要時間" => "data.tech.downloadLatency",
       "ダウンロード総所要時間" => "data.tech.downloadTime",
       "ファイル選択" => "data.tech.fileSelection",
       "ファイル選択のビットレート" => "data.tech.fileBitrate",
       "ファイル選択時の希望・目標" => "data.tech.target",
       "ヘッドホン" => "data.tech.headphones",
       "モバイル 有効な希望設定" => "data.tech.cellEffective",
       "モバイル 設定モード" => "data.tech.cellMode",
       "モバイル 選択設定" => "data.tech.cellSelected",
       "モバイルの希望・選択設定" => "data.tech.cellComparison",
       "モバイル回線" => "data.tech.cellular",
       "モバイル回線での取得量" => "data.tech.cellBytes",
       "モバイル設定モード" => "data.tech.cellModeShort",
       "モバイル設定モードの構成推移" => "data.tech.cellTrend",
       "不明回線での取得量" => "data.tech.unknownBytes",
       "主履歴" => "data.tech.history",
       "主履歴のOS構成推移" => "data.tech.historyOsTrend",
       "主履歴の端末種別" => "data.tech.historyDevices",
       "件" => "data.tech.eventUnit",
       "件数" => "data.tech.eventCount",
       "全体の欠測" => "data.tech.totalMissing",
       "再生エラー報告" => "data.tech.playbackError",
       "再試行報告" => "data.tech.retry",
       "出力経路" => "data.tech.route",
       "出力経路の構成推移" => "data.tech.routeTrend",
       "出力経路の記録件数" => "data.tech.routeCount",
       "分類" => "data.tech.category",
       "分類記録あり" => "data.tech.categoryObserved",
       "単位" => "data.tech.unit",
       "合計" => "data.tech.sum",
       "回線別の希望・固定選択設定" => "data.tech.networkSettings",
       "回線設定レポート" => "data.tech.settingsReport",
       "固定値" => "data.tech.fixed",
       "失敗" => "data.tech.failure",
       "対象件数" => "data.tech.eligible",
       "履歴の端末種別" => "data.tech.deviceType",
       "希望・目標ビットレートの構成推移" => "data.tech.targetTrend",
       "平均" => "data.tech.mean",
       "成功" => "data.tech.success",
       "技術OS別の出力経路構成" => "data.tech.routeOs",
       "技術OS別の接続方式構成" => "data.tech.connectionOs",
       "技術OS別の選択ビットレート構成" => "data.tech.bitrateOs",
       "技術イベントの記録日（JST）" => "data.tech.eventDate",
       "指定期間の対象技術イベント" => "data.tech.totalEvents",
       "指標" => "data.tech.metric",
       "接続方式" => "data.tech.connection",
       "接続方式の構成推移" => "data.tech.connectionTrend",
       "接続方式の記録件数" => "data.tech.connectionCount",
       "日付不明" => "data.tech.unknownDate",
       "最大" => "data.tech.max",
       "最小" => "data.tech.min",
       "有線LAN" => "data.tech.ethernet",
       "有線回線での取得量" => "data.tech.ethernetBytes",
       "未記録" => "data.tech.missing",
       "未設定" => "data.tech.unset",
       "根拠" => "data.tech.evidence",
       "根拠イベント" => "data.tech.evidenceEvent",
       "機器間転送の所要時間" => "data.tech.transferTime",
       "機器間転送結果" => "data.tech.transferResult",
       "機器間転送結果の構成推移" => "data.tech.transferTrend",
       "機器間転送結果の記録件数" => "data.tech.transferCount",
       "欠測" => "data.tech.missingCount",
       "自動" => "data.tech.automatic",
       "観測数" => "data.tech.observed",
       "記録された所要時間の平均" => "data.tech.latencyMean",
       "記録なし" => "data.tech.noRecords",
       "記録日（JST）" => "data.tech.date",
       "記録月（JST）" => "data.tech.month",
       "車載" => "data.tech.car",
       "途切れの報告" => "data.tech.stutter",
       "途切れ・再生エラー・再試行の報告件数" => "data.tech.incidents",
       "週の開始日（月曜・JST）" => "data.tech.week",
       "選択ファイルと目標のビットレート" => "data.tech.fileOverview",
       "選択ファイルのビットレート" => "data.tech.bitrate",
       "選択ファイルのビットレート構成推移" => "data.tech.bitrateTrend",
       "重大エラーフラグ" => "data.tech.fatal",
       "音源解決の所要時間" => "data.tech.resolveTime",
       "音源解決・機器間転送の所要時間" => "data.tech.latency",
       "その他" => "data.tech.other",
       "対象イベント" => "data.tech.targetEvents",
       "希望・目標" => "data.tech.targetShort",
       "希望・目標と選択ファイルの構成比較" => "data.tech.fileCompare",
       "選択ファイル" => "data.tech.selectedFile",
       "ConnectTransferResultの分類件数。" => "data.tech.transferSource",
       "ConnectionInfoの分類件数。" => "data.tech.connectionSource",
       "ConnectionInfoの分類件数。通信量・接続時間とは別です。" => "data.tech.connectionTimeNote",
       "Downloadログに記録された所要時間の平均。異なる処理時間を合算したり再生の待ち時間とはみなしません。" => "data.tech.downloadLatencyNote",
       "JSTの日・週（月曜開始）・月別。表は選択指標、グラフは関連する独立指標も比較します。平均は有効値イベントを等しい重みで計算。日付指定外の値を補いません。" => "data.tech.seriesNote",
       "Wi-Fi・モバイルは別々の設定項目です。Downloadの回線別取得量は各回線の記録値を使用し、経路別の取得量と混同・合算しません。旧形式等で回線別の項目が未記録なら回線別図は表示しません。実測0 Bは有効。自動・未設定を0 kbpsとして平均しません。" => "data.tech.networkNote",
       "ファイル選択イベントごとの平均。選択ファイルと希望・目標は別記録です。再生中の実測速度・聴感の評価ではありません。" => "data.tech.fileMeanNote",
       "ファイル選択時のビットレート記録（選択ファイル値と希望・目標を区別、bpsをkbpsへ換算）を集計します。指定期間の選択・目標の合算頻度上位6値を固定し、残りはその他。再生中の実測速度や可聴音質の判定ではありません。" => "data.tech.bpsDistNote",
       "ログに記録された所要時間のイベント平均。遅延の原因は分かりません。" => "data.tech.latencyNote",
       "主履歴の記録件数。端末台数ではありません。技術ログと結合しません。" => "data.tech.historyOsNote",
       "出力区間終了で報告された経路の件数です。接続時間、実際に届いた先、機器名、台数は分かりません。" => "data.tech.routeNote",
       "出力区間終了ログの分類件数。" => "data.tech.routeClass",
       "出力区間終了ログの経路分類の件数構成。利用時間・機器台数ではありません。" => "data.tech.routeCompositionNote",
       "分類別の記録件数です。共通の対象件数・有効分類数・欠測数を各棒に表示。未記録は分類が無かった件数です。" => "data.tech.categoryNote",
       "各回線の取得バイトフィールドの記録合計（1 MiB=1,048,576 B）。未記録は0にしません。CDN・キャッシュ等とは別の分類軸なので足し合わせません。" => "data.tech.networkBytesNote",
       "各指標の対象件数はその技術イベントの件数。kbpsは1,000 bpsです。ログ上の選択ファイルや設定値と、再生中の実測速度・聴こえた音質は別物です。" => "data.tech.metricsNote",
       "各期間にログの値があるDownloadイベントの取得量合計。経路別と回線別は別の分類軸で、全通信量・実効速度を推計しません。" => "data.tech.seriesBytesNote",
       "回線別の設定報告値を比較します。有効な希望設定と固定選択値は独立した観測数。自動・未設定を0 kbpsにはしません。" => "data.tech.settingsNote",
       "回線設定レポートのモード。自動・未設定は固定選択値とは別です。" => "data.tech.modeNote",
       "所要時間のイベント平均を別系列で表示。異なる種類の処理時間であり、合算や待ち時間の推計はしません。" => "data.tech.latencySeparate",
       "端末種別は主履歴件数。接続方式・機器間転送結果はそれぞれ別の技術ログ件数です。端末台数ではなく、同時刻やプラットフォームだけでログ同士を結びつけません。端末固有名・IP・位置は表示しません。" => "data.tech.devicesNote",
       "解決・転送の所要時間は別処理の値。途切れ、再生エラー、再試行は報告件数で、重大フラグは記録された有効な0・1の合計です。全再生を分母にした障害率、待ち時間、発生原因は分かりません。" => "data.tech.qualityNote",
       "記録された報告件数または有効な重大フラグの合計。報告がないことを障害ゼロとはみなしません。" => "data.tech.eventCountNote",
       "記録の合計。1 MiB=1,048,576 B。欠測があれば一部の取得イベントだけの合計です。Spotify APはSpotifyのアクセスポイントで、Wi-Fiのアクセスポイントを指しません。経路別の値を回線別と同一視しません。" => "data.tech.originBytesNote",
       "重大フラグは再生エラーの一部です。報告件数は障害率ではなく該当ログの無い期間を障害ゼロともみなしません。各系列は異なるイベント種類、足し合わせません。" => "data.tech.incidentsNote",
       "音源解決と機器間転送は異なる処理。平均は個々の有効な観測から計算。合算や因果関係の推測をしません。" => "data.tech.latencyOverviewNote",
       "各バーは指定期間の全AudioFileSelectionイベントに対する構成比。希望・目標と選択ファイルは共通の対象分母ですが、各値の有効観測数は別々です。上位6つの実記録ビットレートを両項目合算の記録頻度で選び、残りはその他。同一イベントの両値が有効な場合だけ一致・上下を比較します（選択ファイルの要約）。数値の比率であり可聴音質の評価ではありません。" => "data.tech.compareNote",
       "日付フィルター内の記録だけを集計するため、両端の週・月は途中から／途中までの場合があります。空白は値が未記録、0は有効なゼロ値です。" => "data.tech.lineSuffix",
       "グラフは日付フィルター内の集計で、表の文字検索とページ移動には左右されません。各値に観測数・対象件数・欠測を添えます。技術OS別の図は同一イベントにOS分類があるときのみ表示します。未取得・旧形式の場合は主履歴OSで補完しません。" => "data.tech.pageSuffix",
       "{from}〜{to}（{shown}期間）。" => "data.tech.lineRange",
       "全{total}期間のうち直近{shown}期間（{from}〜{to}）を表示。古い期間は開始・終了日を指定してください。" => "data.tech.lineTruncated",
       "分母は各期間の対象イベント全件。未記録も分母に残し、対象イベント0の期間は空欄。" => "data.tech.distDenom",
       "{from}〜{to}。" => "data.tech.distRange",
       "直近{shown} / {total}期間（{from}〜{to}）。古い期間は日付で絞り込めます。" => "data.tech.distTrunc",
       "指定期間内のみを集計し、両端の週・月は途中の場合があります。要約は日付指定全体です。" => "data.tech.distSuffix",
       "同じ技術イベントに記録されたOS分類のみ使用。OS未記録は別の分母。各OSのイベント数で100%にし、同時刻の別イベント・端末固有名は使いません。" => "data.tech.osSuffix",
       "アルバム" => "data.discovery.album",
       "アーティスト" => "data.discovery.artist",
       "データ不足" => "data.discovery.insufficient",
       "プレイリスト" => "data.discovery.playlist",
       "リストに収録" => "data.discovery.playlistReason",
       "ルール点" => "data.discovery.score",
       "ローカルの根拠" => "data.discovery.evidence",
       "上位候補" => "data.discovery.topCandidates",
       "主履歴（正の再生時間）" => "data.discovery.primaryPositive",
       "保存" => "data.discovery.saved",
       "保存済み" => "data.discovery.savedReason",
       "候補の異なる録音" => "data.discovery.distinctCandidates",
       "候補母数" => "data.discovery.eligible",
       "再発掘の根拠" => "data.discovery.rediscoverEvidence",
       "基準：最後の掲載が新しい順" => "data.discovery.baseline",
       "履歴でURI一致" => "data.discovery.matched",
       "推薦ログ" => "data.discovery.recommendations",
       "掲載回数・チャンネル数" => "data.discovery.appearanceScore",
       "方法" => "data.discovery.method",
       "曲" => "data.discovery.trackUnit",
       "曲名" => "data.discovery.title",
       "曲名あり・未記録" => "data.discovery.namedNew",
       "曲名なし・未記録" => "data.discovery.unnamedNew",
       "検証中に聴かれた候補" => "data.discovery.testHeard",
       "検証期間に聴かれた候補" => "data.discovery.testListened",
       "検証期間の正の聴取（URIあり）" => "data.discovery.testPositive",
       "正の再生記録" => "data.discovery.positiveRecord",
       "正の再生記録がある録音" => "data.discovery.positiveRecordings",
       "照合保留" => "data.discovery.hold",
       "的中" => "data.discovery.hits",
       "的中割合（0〜1）" => "data.discovery.precision",
       "経過日数" => "data.discovery.days",
       "訓練時点で照合できる候補" => "data.discovery.trainEligible",
       "評価状態" => "data.discovery.evaluationStatus",
       "過去データの参考値" => "data.discovery.reference",
       "選んだ理由" => "data.discovery.reason",
       "録音のURI" => "data.discovery.uri",
       "ローカルの曲名なし（URIのみで照合）" => "data.discovery.noLocalTitle",
       "URIなし履歴に同じ曲名・アーティストがあり、同一録音か不明" => "data.discovery.ambiguous",
       "未記録は、このプロファイルの長期・通常履歴と補助再生ログに該当URIがないという意味です。0 ms・時間不明でも既記録から外しません。URIのない通常履歴で曲名・アーティスト名が一致すれば照合保留。異なるURIの録音は合算せず、推薦の掲載だけでは聴取扱いにしません。" => "data.discovery.unrecordedNote",
       "保存+3、プレイリスト+2、推薦掲載回数（上限3点）、掲載チャンネル数（上限2点）、直近30日間に正の再生時間がある同アーティスト記録数（上限3点）。履歴の末尾を基準にし、同点はURI順。同じアーティストから2曲目を出す前に他の1曲目を表示します。" => "data.discovery.rankingNote",
       "絞り込み期間は傾向の集計だけに適用し、既記録の照合は全期間です。" => "data.discovery.candidateScope",
       "推薦に{rec}枠・{channels}種類で掲載" => "data.discovery.recommendReason",
       "直近30日の同アーティスト聴取{recent}件" => "data.discovery.recentReason",
       "主履歴に{listens}件。最後の正の再生記録から{days}日。" => "data.discovery.rediscoverReason",
       "新しい候補ではなく、以前に聴いた曲です。主履歴に正の再生時間があり、直近の正の音楽記録を基準に90日以上空いたURIだけを表示。0 ms・時間不明は再生回数にも最終聴取日にも数えません。回数、経過日数、URIを使いアーティスト別に交互に並べます。" => "data.discovery.rediscoverNote",
       "正の聴取履歴が少なくとも60日分必要です。" => "data.discovery.evalMinDays",
       "二手法が選んだ上位10曲のうち、検証期間にURI一致かつ正の再生記録があった割合です。" => "data.discovery.evalSufficient",
       "訓練候補20曲、検証期間にURI付きで聴いた5曲が最低条件です。" => "data.discovery.evalMinCandidates",
       "記録末尾の30日間を検証に分離し、境界前に掲載された推薦ログと当時のURI既記録除外だけを使用。日付のない保存・曲情報・アーティスト嗜好・照合保留は過去時点を再現できないため使いません。本番の全ルールの精度でも、未再生を低評価とみなした結果でもありません。" => "data.discovery.evalScope",
       _=>return None
    })
}
pub(in crate::analysis) fn part(s: &str) -> Value {
    json!({"key":key_for(s).unwrap_or(""),"fallback":s})
}
pub(in crate::analysis) fn dynamic(key: &str, params: Value, fallback: &str) -> Value {
    json!({"key":key,"params":params,"fallback":fallback})
}
/// Recursion is deliberately restricted to the presentation fields of these response types.
/// Discovery has raw track titles, artists and albums; never annotate those fields (even if
/// their spelling happens to equal a translated UI term). Raw URI/keys/counts aren't touched.
pub(in crate::analysis) fn annotate(v: &mut Value, technical: bool) {
    match v {
        Value::Array(values) => {
            for child in values {
                annotate(child, technical)
            }
        }
        Value::Object(map) => {
            for child in map.values_mut() {
                annotate(child, technical)
            }
            let fields: &[&str] = if technical {
                &[
                    "label", "title", "unit", "note", "metric", "category", "source", "period",
                    "month", "value",
                ]
            } else {
                &[
                    "label", "unit", "note", "source", "reason", "method", "value",
                ]
            };
            for &field in fields {
                let meta = format!("{field}Key");
                if map.contains_key(&meta) || map.contains_key(&format!("{field}Parts")) {
                    continue;
                }
                if let Some(key) = map.get(field).and_then(Value::as_str).and_then(key_for) {
                    map.insert(meta, json!(key));
                }
            }
        }
        _ => {}
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn annotation_preserves_raw_fields_even_when_equal_to_translated_label() {
        let mut v = json!({"title":"未記録","artist":"保存","album":"曲名","uri":"spotify:track:0000000000000000000001",
            "rows":[{"source":"保存","reason":"保存済み","score":3}],"columns":[{"key":"title","label":"曲名"}]});
        annotate(&mut v, false);
        assert!(
            v.get("titleKey").is_none()
                && v.get("artistKey").is_none()
                && v.get("albumKey").is_none()
                && v.get("uriKey").is_none()
        );
        assert_eq!(v["title"], "未記録");
        assert_eq!(v["rows"][0]["sourceKey"], "data.discovery.saved");
        assert_eq!(v["columns"][0]["labelKey"], "data.discovery.title");
        let mut t = json!({"title":"選択ファイルのビットレート","series":[{"key":"missing","label":"未記録","points":[{"label":"2025-01","value":null},{"label":"その他","value":0,"source":"AudioFileSelection"}]}]});
        annotate(&mut t, true);
        assert_eq!(t["titleKey"], "data.tech.bitrate");
        assert_eq!(t["series"][0]["labelKey"], "data.tech.missing");
        assert!(t["series"][0]["points"][0].get("labelKey").is_none());
        assert_eq!(t["series"][0]["points"][1]["labelKey"], "data.tech.other");
        assert_eq!(t["series"][0]["points"][1]["value"], 0);
        assert!(t["series"][0]["points"][1].get("sourceKey").is_none());
    }
}
