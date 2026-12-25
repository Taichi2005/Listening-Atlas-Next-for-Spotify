//! Stable management and import message identifiers. Existing safe Japanese
//! IPC strings remain the fallback; no raw exceptions, files or private paths
//! are interpolated into the keys.
pub(super) fn key(message: &str) -> Option<&'static str> {
    Some(match message {
        "プレイリスト名の復元プレビューができました" => "data.job.playlistPreviewReady",
        "プレイリスト名を復元しました" => "data.job.playlistRefreshDone",
        "プレイリスト項目を照合しています…" => "data.job.playlistComparing",
        "プレイリスト名を保存しています…" => "data.job.playlistApplying",
        "data.playlist.wrongType" => "data.playlist.wrongType",
        "data.playlist.notImported" => "data.playlist.notImported",
        "data.playlist.noPlaylistFile" => "data.playlist.noPlaylistFile",
        "data.playlist.noEvidence" => "data.playlist.noEvidence",
        "data.playlist.itemsMismatch" => "data.playlist.itemsMismatch",
        "data.playlist.metadataMismatch" => "data.playlist.metadataMismatch",
        "data.playlist.zipMismatch" => "data.playlist.zipMismatch",
        "data.playlist.previewChanged" => "data.playlist.previewChanged",
        "data.playlist.limit" => "data.playlist.limit",
        "data.playlist.previewExpired" => "data.playlist.previewExpired",
        "履歴更新のプレビューが完了しました" => "data.job.historyPreviewReady",
        "現在の履歴を確認しています…" => "data.job.historyCheckingExisting",
        "再生履歴の差分を照合しています…" => "data.job.historyComparing",
        "履歴の差分を保存しています…" => "data.job.historyApplying",
        "履歴更新が完了しました" => "data.job.historyUpdateDone",
        "data.import.historyPreviewExpired" => "data.import.historyPreviewExpired",
        "data.import.historyArchiveChanged" => "data.import.historyArchiveChanged",
        "data.import.historyReceiptLimit" => "data.import.historyReceiptLimit",
        "data.import.historyWrongType" => "data.import.historyWrongType",
        "data.import.historyNotImported" => "data.import.historyNotImported",
        "data.import.historyNoHistory" => "data.import.historyNoHistory",
        "data.import.historyReceiptMismatch" => "data.import.historyReceiptMismatch",
        "data.import.historyRowLimit" => "data.import.historyRowLimit",
        "data.import.historyPreviewChanged" => "data.import.historyPreviewChanged",
        "data.import.localZip" => "data.import.localZip",
        "data.import.cancelled" => "data.import.cancelled",
        "処理状態を取得できません。アプリを起動し直してください。" => "data.error.state",
        "処理が中断されました。" => "data.error.interrupted",
        "検索条件が大きすぎるか不正です。" => "data.error.queryInvalid",
        "データを読み出せません。" => "data.error.read",
        "ジョブが見つかりません。" => "data.job.notFound",
        "キャンセルしています…" => "data.job.cancelling",
        "SpotifyのエクスポートZIPを選択（最大3個）" => "data.dialog.import",
        "一度に選べるZIPは1〜3個です。" => "data.import.selectionCount",
        "ローカルのZIPファイルを選択してください。" => "data.import.localZip",
        "同じZIPが複数選ばれています。" => "data.import.duplicateSelection",
        "公式Wrappedを更新するAccount ZIPまたはWrappedYYYY.jsonを選択" => "data.dialog.wrapped",
        "以前取り込んだ同じTechnical ZIPを選択" => "data.dialog.technical",
        "取込方法が不正です。" => "data.import.invalidMethod",
        "対応するローカルファイルを選択してください。" => "data.import.localFile",
        "このプロフィールは取込中です。" => "data.import.profileBusy",
        "別の取込が終わるまでお待ちください。" => "data.import.otherBusy",
        "ZIPを確認しています…" => "data.job.checkingZip",
        "ZIPを確認中" => "data.job.checkingArchive",
        "Wrappedの元資料を確認しています…" => "data.job.checkingWrapped",
        "取込処理が中断されました。" => "data.job.importInterrupted",
        "取込が完了しました" => "data.job.done",
        "取込をキャンセルしました" => "data.job.cancelled",
        "取込できませんでした" => "data.job.failed",
        "公式資料の種類が不正です。" => "data.wrapped.invalidEvidence",
        "既定ブラウザーを開けませんでした。" => "data.error.openBrowser",
        "有効なSpotifyの曲・名義・アルバムIDがありません。" => "data.error.spotifyEntityId",
        "有効なSpotify曲IDがありません。" => "data.error.spotifyTrackId",
        "同じ保存先で起動中のListening Atlas Nextを閉じてから、もう一度起動してください。保存先の書き込み権限も確認してください。" => "data.error.instance",
        "保存領域を開けません。空き容量と書き込み権限を確認してください。" => "data.profile.storageOpen",
        "不正なプロフィールIDです。" => "data.profile.invalidId",
        "保存先を作成できません。" => "data.profile.storageCreate",
        "プロフィール名は1〜64文字で入力してください。" => "data.profile.nameLength",
        "そのプロフィール名は既に使われています。" => "data.profile.nameUsed",
        "プロフィールが見つかりません。" => "data.profile.notFound",
        "このプロフィールのデータベースが見つかりません。" => "data.profile.databaseMissing",
        "印を付ける項目が不正です。" => "data.profile.markInvalid",
        "データベースに記録できませんでした。" => "data.import.databaseWrite",
        "取り込みをキャンセルしました。" => "data.import.cancelled",
        "一度に選べるのは異なる種類のZIPを1～3個です。" => "data.import.sourceCount",
        "同じ種類のZIPは重ねて取り込めません。今回の変更は保存していません。" => "data.import.duplicateSource",
        "展開サイズの合計が上限を超えています。" => "data.import.extractedLimit",
        "保存を確定中" => "data.job.committing",
        "ZIPの構造・内容を確認できません。元のSpotify ZIPを選んでください。" => "data.import.archiveInvalid",
        "ZIPの展開サイズまたは圧縮率が安全上限を超えています。" => "data.import.archiveLimit",
        "選んだZIPを開けませんでした。" => "data.import.archiveOpen",
        "ZIPの種類が不明、または複数の種類が混在しています。Spotifyの元のZIPを1種類ずつ指定してください。" => "data.import.archiveKind",
        "ZIPを読み込み中" => "data.job.readingZip",
        "JSONの構造・値またはサイズが対象形式に合いません。変更は保存していません。" => "data.import.invalidJson",
        "この年のWrapped形式はまだ対応していません。" => "data.wrapped.unsupported",
        "以前取り込んだ同じ技術データZIPを指定してください。" => "data.technical.sameZip",
        "技術データが未取込です。先に通常のZIP取込を行ってください。" => "data.technical.notImported",
        "既存データと同一の元資料か検証しています…" => "data.job.verifyingSource",
        "保存を確定しています…" => "data.job.confirmingSave",
        "既存の技術記録と一致しません。別のZIPを指定する場合は、新しいプロフィールをご利用ください。" => "data.technical.sourceMismatch",
        "既存の技術記録または推薦記録と一致しないため、更新していません。同じ元ZIPをご確認ください。" => "data.technical.recordsMismatch",
        "年の指定が不正です。" => "data.wrapped.invalidYear",
        "順位の指定が不正です。" => "data.wrapped.invalidRank",
        "補足の種類が不正です。" => "data.wrapped.invalidCategory",
        "補足の文字数または形式が不正です。" => "data.wrapped.noteFormat",
        "この種類はSpotify IDを指定できません。" => "data.wrapped.uriNotAllowed",
        "Spotify IDの形式が不正です。" => "data.wrapped.uriInvalid",
        "SpotifyのWrappedYYYY.json、または通常データZIPを選んでください。既存データは変更していません。" => "data.wrapped.refreshInvalid",
        "処理を完了できませんでした。" => "data.error.generic",
        "処理しています…" => "data.job.working",
        _ => return None,
    })
}
pub(super) fn known_progress(message: &str) -> Option<&'static str> {
    key(message).filter(|k|k.starts_with("data.job."))
}
/// Native file selectors have no webview translation layer. Only these
/// static titles and the five supported locale identifiers are accepted.
pub(super) fn dialog_title(locale: Option<&str>, key: &str) -> &'static str {
    let locale = locale.unwrap_or("ja");
    match (locale, key) {
        ("en", "data.dialog.import") => "Select Spotify export ZIP files (up to 3)",
        ("zh-CN", "data.dialog.import") => "选择 Spotify 导出的 ZIP 文件（最多 3 个）",
        ("zh-TW", "data.dialog.import") => "選擇 Spotify 匯出的 ZIP 檔案（最多 3 個）",
        ("ko", "data.dialog.import") => "Spotify 내보내기 ZIP 파일 선택(최대 3개)",
        ("en", "data.dialog.wrapped") => "Select the Account ZIP or WrappedYYYY.json to update official Wrapped",
        ("zh-CN", "data.dialog.wrapped") => "选择 Account ZIP 或 WrappedYYYY.json 以更新官方 Wrapped",
        ("zh-TW", "data.dialog.wrapped") => "選擇 Account ZIP 或 WrappedYYYY.json 以更新官方 Wrapped",
        ("ko", "data.dialog.wrapped") => "공식 Wrapped를 업데이트할 Account ZIP 또는 WrappedYYYY.json 파일 선택",
        ("en", "data.dialog.technical") => "Select the same Technical ZIP previously imported",
        ("zh-CN", "data.dialog.technical") => "选择之前导入的同一个 Technical ZIP 文件",
        ("zh-TW", "data.dialog.technical") => "選擇先前匯入的相同 Technical ZIP 檔案",
        ("ko", "data.dialog.technical") => "이전에 가져온 동일한 Technical ZIP 파일 선택",
        ("en", "data.dialog.artwork") => "Select local cover artwork",
        ("zh-CN", "data.dialog.artwork") => "选择本地封面图片",
        ("zh-TW", "data.dialog.artwork") => "選擇本機封面圖片",
        ("ko", "data.dialog.artwork") => "로컬 커버 이미지 선택",
        ("en", "data.dialog.filterArtwork") => "Images (PNG / JPEG / WebP)",
        ("zh-CN", "data.dialog.filterArtwork") => "图片（PNG / JPEG / WebP）",
        ("zh-TW", "data.dialog.filterArtwork") => "圖片（PNG / JPEG / WebP）",
        ("ko", "data.dialog.filterArtwork") => "이미지 (PNG / JPEG / WebP)",
        ("zh-CN", "data.dialog.filterWrapped") => "账户 ZIP / Wrapped JSON",
        ("zh-TW", "data.dialog.filterWrapped") => "帳戶 ZIP / Wrapped JSON",
        ("ko", "data.dialog.filterWrapped") => "계정 ZIP / Wrapped JSON",
        ("zh-CN", "data.dialog.filterTechnical") => "技术日志 ZIP",
        ("zh-TW", "data.dialog.filterTechnical") => "技術記錄 ZIP",
        ("ko", "data.dialog.filterTechnical") => "기술 로그 ZIP",
        (_, "data.dialog.artwork") => "ローカルのジャケット画像を選択",
        (_, "data.dialog.filterArtwork") => "画像（PNG / JPEG / WebP）",
        ("en", "data.dialog.filterWrapped") => "Account ZIP / Wrapped JSON",
        (_, "data.dialog.filterWrapped") => "アカウント ZIP / Wrapped JSON",
        ("en", "data.dialog.filterTechnical") => "Technical ZIP",
        (_, "data.dialog.filterTechnical") => "技術ログ ZIP",
        (_, "data.dialog.import") => "SpotifyのエクスポートZIPを選択（最大3個）",
        (_, "data.dialog.wrapped") => "公式Wrappedを更新するAccount ZIPまたはWrappedYYYY.jsonを選択",
        (_, "data.dialog.technical") => "以前取り込んだ同じTechnical ZIPを選択",
        _ => "Spotify",
    }
}
// This warning is shown before the WebView can read the stored UI language.
// All five supported languages remain available; Japanese is listed first.
pub(super) const STARTUP_WARNING: &str = concat!(
    "同じ保存先で起動中の Listening Atlas Next を閉じてから、もう一度起動してください。保存先の書き込み権限も確認してください。\n\n",
    "Close Listening Atlas Next using the same data folder, then try again. Check write permission for that folder.\n\n",
    "请关闭正在使用同一数据目录的 Listening Atlas Next，然后重试，并检查该目录的写入权限。\n\n",
    "請關閉正在使用相同資料夾的 Listening Atlas Next，再試一次，並確認該資料夾的寫入權限。\n\n",
    "같은 데이터 폴더를 사용하는 Listening Atlas Next를 닫은 뒤 다시 시도하세요. 해당 폴더의 쓰기 권한을 확인하세요."
);
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_keys_and_native_locale_bounds() {
        assert_eq!(key("ZIPを読み込み中"), Some("data.job.readingZip"));
        assert_eq!(known_progress("同じ種類のZIPは重ねて取り込めません。今回の変更は保存していません。"), None);
        assert_eq!(key("C:/synthetic/private-path.zip"), None);
        for locale in ["en","zh-CN","zh-TW","ko"] {
            for key in ["data.dialog.wrapped","data.dialog.artwork","data.dialog.filterArtwork","data.dialog.filterWrapped","data.dialog.filterTechnical"] {
                assert_ne!(dialog_title(Some(locale),key),dialog_title(Some("ja"),key));
            }
        }
        assert_eq!(dialog_title(Some("unrecognized"),"data.dialog.technical"),dialog_title(None,"data.dialog.technical"));
    }
}
