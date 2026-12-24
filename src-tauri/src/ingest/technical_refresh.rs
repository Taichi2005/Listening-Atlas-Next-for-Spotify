use super::{archive, check, normalize, sql, R};
use rusqlite::{Connection, TransactionBehavior};
use serde_json::{json, Value};
use std::{path::Path, sync::atomic::AtomicBool};

/// Enrich an existing Technical export without replacing its event identities,
/// recommendations, or any other profile data. We compare the entire existing
/// normalized snapshot (including repetitions) with the same ZIP before writes.
/// A different ZIP must use a separate profile rather than silently replacing history.
pub(crate) fn refresh_technical(
    c: &mut Connection,
    path: &Path,
    progress: &mut dyn FnMut(u64, u64, &str),
    cancel: &AtomicBool,
) -> R<Value> {
    check(cancel)?;
    let a = archive::open(path, cancel)?;
    if a.kind != "technical" {
        return Err("以前取り込んだ同じ技術データZIPを指定してください。".into());
    }
    let tx = sql(c.transaction_with_behavior(TransactionBehavior::Immediate))?;
    let exists = sql(tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM main.sources WHERE kind='technical')",
        [],
        |r| r.get::<_, bool>(0),
    ))?;
    if !exists {
        return Err("技術データが未取込です。先に通常のZIP取込を行ってください。".into());
    }
    // Only fresh temporary tables receive the archive's technical/recommendation rows.
    sql(tx.execute_batch("CREATE TEMP TABLE tech(id INTEGER PRIMARY KEY,event_id INTEGER NOT NULL,ts INTEGER NOT NULL,kind TEXT NOT NULL,uri TEXT,metric TEXT NOT NULL,value REAL,category TEXT);
      CREATE TEMP TABLE recommendations(id INTEGER PRIMARY KEY,ts INTEGER NOT NULL,channel TEXT NOT NULL,uri TEXT NOT NULL);
      CREATE TEMP TABLE wrapped_concepts(year INTEGER NOT NULL,uri TEXT NOT NULL,term TEXT NOT NULL,PRIMARY KEY(year,uri,term));
      CREATE INDEX temp.new_event_idx ON tech(event_id);
      CREATE INDEX temp.new_rec_idx ON recommendations(ts,channel,uri);"))?;
    let mut zip = a.zip;
    let mut done = 0;
    let mut rows = 0;
    let mut pl = 0;
    for (i, m) in a.entries.iter().enumerate() {
        check(cancel)?;
        let mut entry = zip.by_index(i).map_err(|_| archive::invalid())?;
        let data = archive::read(&mut entry, m, &mut done, a.size, progress, cancel)?;
        if m.dir || !m.name.ends_with(".json") {
            continue;
        }
        let name = m.name.rsplit('/').next().ok_or_else(archive::invalid)?;
        let cx = normalize::Input {
            db: &tx,
            kind: "technical",
            name,
            cancel,
        };
        normalize::consume(
            &cx,
            data.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&data),
            &mut rows,
            &mut pl,
        )?;
    }
    check(cancel)?;
    progress(done, a.size, "既存データと同一の元資料か検証しています…");
    let result = merge(&tx, cancel)?;
    // The normalizer caches insert statements qualified by SQLite's temp
    // lookup. Flush before dropping the temporary tables and returning.
    tx.flush_prepared_statement_cache();
    sql(tx.execute_batch("DROP TABLE temp.tech; DROP TABLE temp.recommendations; DROP TABLE temp.wrapped_concepts; DROP TABLE temp.event_link;"))?;
    check(cancel)?;
    progress(done, a.size, "保存を確定しています…");
    sql(tx.commit())?;
    Ok(result)
}
const EXTRA:&str="'platform','wifi_bytes','carrier_bytes','ethernet_bytes','unknown_bytes','download_ms','cdn_resolve_ms'";
fn merge(c: &Connection, cancel: &AtomicBool) -> R<Value> {
    // Event IDs previously start at an offset determined by the order of
    // other ZIPs selected with Technical. Match relative ordered IDs and
    // compare all the original observations, with grouping preserving multiplicity.
    sql(c.execute_batch("CREATE TEMP TABLE event_link(old_id INTEGER PRIMARY KEY,new_id INTEGER UNIQUE NOT NULL);
       INSERT INTO temp.event_link SELECT o.event_id,n.event_id
       FROM (SELECT event_id,row_number() OVER(ORDER BY event_id) ordinal FROM (SELECT DISTINCT event_id FROM main.tech WHERE metric='event')) o
       JOIN (SELECT event_id,row_number() OVER(ORDER BY event_id) ordinal FROM (SELECT DISTINCT event_id FROM temp.tech WHERE metric='event')) n ON o.ordinal=n.ordinal;"))?;
    let count = |q: &str| sql(c.query_row(q, [], |r| r.get::<_, i64>(0)));
    let before = count("SELECT COUNT(*) FROM main.tech WHERE metric='event'")?;
    let after = count("SELECT COUNT(*) FROM temp.tech WHERE metric='event'")?;
    let links = count("SELECT count(*) FROM temp.event_link")?;
    if before!=after||before!=links||count("SELECT count(*) FROM main.tech t LEFT JOIN temp.event_link e ON t.event_id=e.old_id WHERE e.old_id IS NULL")?>0||count("SELECT count(*) FROM temp.tech t LEFT JOIN temp.event_link e ON t.event_id=e.new_id WHERE e.new_id IS NULL")?>0 {return Err("既存の技術記録と一致しません。別のZIPを指定する場合は、新しいプロフィールをご利用ください。".into())}
    let old=format!("SELECT e.old_id,t.ts,t.kind,t.uri,t.metric,t.value,t.category,count(*) n FROM main.tech t JOIN temp.event_link e ON e.old_id=t.event_id WHERE t.metric NOT IN ({EXTRA}) GROUP BY e.old_id,t.ts,t.kind,t.uri,t.metric,t.value,t.category");
    let new=format!("SELECT e.old_id,t.ts,t.kind,t.uri,t.metric,t.value,t.category,count(*) n FROM temp.tech t JOIN temp.event_link e ON e.new_id=t.event_id WHERE t.metric NOT IN ({EXTRA}) GROUP BY e.old_id,t.ts,t.kind,t.uri,t.metric,t.value,t.category");
    let original_rec =
        "SELECT ts,channel,uri,count(*) n FROM main.recommendations GROUP BY ts,channel,uri";
    let new_rec =
        "SELECT ts,channel,uri,count(*) n FROM temp.recommendations GROUP BY ts,channel,uri";
    let differences = |a: &str, b: &str| {
        sql(c.query_row(
            &format!("SELECT EXISTS(SELECT 1 FROM ({a} EXCEPT {b}) LIMIT 1)"),
            [],
            |r| r.get::<_, bool>(0),
        ))
    };
    if differences(&old, &new)?
        || differences(&new, &old)?
        || differences(original_rec, new_rec)?
        || differences(new_rec, original_rec)?
    {
        return Err("既存の技術記録または推薦記録と一致しないため、更新していません。同じ元ZIPをご確認ください。".into());
    }
    check(cancel)?;
    let extra_before = count(&format!(
        "SELECT count(*) FROM main.tech WHERE metric IN ({EXTRA})"
    ))?;
    // Idempotently replace only the newly supported fields, never the old
    // observations, event IDs, recommendation rows or any other profile table.
    sql(c.execute(
        &format!("DELETE FROM main.tech WHERE metric IN ({EXTRA})"),
        [],
    ))?;
    let extra_after=sql(c.execute(&format!("INSERT INTO main.tech(event_id,ts,kind,uri,metric,value,category)
       SELECT e.old_id,t.ts,t.kind,t.uri,t.metric,t.value,t.category FROM temp.tech t JOIN temp.event_link e ON e.new_id=t.event_id WHERE t.metric IN ({EXTRA})"),[]))?;
    // Daylist candidates are new local evidence only and are sourced solely
    // from Technical. Do not touch Wrapped or its personal supplements.
    sql(c.execute_batch("CREATE TABLE IF NOT EXISTS main.wrapped_concepts(year INTEGER NOT NULL,uri TEXT NOT NULL,term TEXT NOT NULL,PRIMARY KEY(year,uri,term));
      DELETE FROM main.wrapped_concepts;
      INSERT INTO main.wrapped_concepts SELECT year,uri,term FROM temp.wrapped_concepts;"))?;
    check(cancel)?;
    Ok(
        json!({"kind":"technical_refresh","eventsBefore":before,"eventsAfter":after,"metricsBefore":extra_before,"metricsAfter":extra_after,"recommendationSlots":count("SELECT count(*) FROM main.recommendations")?}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    fn zip(contents: &str) -> std::path::PathBuf {
        let p =
            std::env::temp_dir().join(format!("atlas-tech-refresh-{}.zip", uuid::Uuid::new_v4()));
        let mut z = zip::ZipWriter::new(std::fs::File::create(&p).unwrap());
        z.start_file(
            "Spotify Technical Log Information/AudioFileSelection.json",
            zip::write::SimpleFileOptions::default(),
        )
        .unwrap();
        z.write_all(contents.as_bytes()).unwrap();
        z.finish().unwrap();
        p
    }
    fn fixture() -> Connection {
        let c = Connection::open_in_memory().unwrap();
        super::super::init(&c).unwrap();
        c.execute("INSERT INTO sources VALUES('technical')", [])
            .unwrap();
        c.execute_batch("CREATE TABLE marks(key TEXT PRIMARY KEY); INSERT INTO marks VALUES('anonymous');
            INSERT INTO tech(event_id,ts,kind,metric,value) VALUES(41,1704067200,'AudioFileSelection','event',1),(41,1704067200,'AudioFileSelection','bitrate_bps',160000),(42,1704067200,'AudioFileSelection','event',1),(42,1704067200,'AudioFileSelection','bitrate_bps',160000);").unwrap();
        c
    }
    const SAME: &str = r#"[{"timestamp_utc":"2024-01-01T00:00:00Z","message_bitrate":160000,"context_os_name":"Windows"},{"timestamp_utc":"2024-01-01T00:00:00Z","message_bitrate":160000,"context_os_name":"iOS"}]"#;
    #[test]
    fn same_archive_enriches_and_preserves_event_ids() {
        let mut c = fixture();
        let p = zip(SAME);
        let stop = AtomicBool::new(false);
        for i in [0, 2] {
            let r = refresh_technical(&mut c, &p, &mut |_, _, _| {}, &stop).unwrap();
            assert_eq!(r["eventsBefore"], 2);
            assert_eq!(r["eventsAfter"], 2);
            assert_eq!(r["metricsBefore"], i);
            assert_eq!(r["metricsAfter"], 2);
        }
        let x=c.query_row("SELECT group_concat(category,',') FROM (SELECT category FROM tech WHERE metric='platform' ORDER BY event_id)",[],|r|r.get::<_,String>(0)).unwrap();
        assert_eq!(x, "windows,ios");
        assert_eq!(
            c.query_row("SELECT count(*) FROM marks", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            1
        );
        assert_eq!(
            c.query_row("SELECT min(event_id) FROM tech", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            41
        );
        std::fs::remove_file(p).unwrap();
    }
    #[test]
    fn daylist_candidates_are_separate_same_year_and_preserve_ambiguity() {
        let c = fixture();
        let f = AtomicBool::new(false);
        let cx = normalize::Input {
            db: &c,
            kind: "technical",
            name: "DaylistGenerated.json",
            cancel: &f,
        };
        let data=br#"[{"timestamp_utc":"2024-12-31T15:00:00Z","message_tracks":[],"message_title_concepts":["spotify:concept:AAAAAAAAAAAAAAAAAAAAAA"],"message_title_terms":["Synthetic A"],"message_description_concepts":["spotify:concept:AAAAAAAAAAAAAAAAAAAAAA"],"message_description_terms":["Synthetic B"],"message_recsplanation_concepts":["spotify:concept:BBBBBBBBBBBBBBBBBBBBBB"],"message_recsplanation_terms":[] }]"#;
        normalize::consume(&cx, data, &mut 0, &mut 0).unwrap();
        assert_eq!(
            c.query_row(
                "SELECT count(*) FROM wrapped_concepts WHERE year=2025",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
            2
        );
        assert_eq!(
            c.query_row("SELECT count(*) FROM wrapped WHERE year=2025", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
    }
    #[test]
    fn changed_or_cancelled_is_atomic() {
        let mut c = fixture();
        let p = zip(&SAME.replace("160000", "320000"));
        let stop = AtomicBool::new(false);
        assert!(refresh_technical(&mut c, &p, &mut |_, _, _| {}, &stop).is_err());
        assert_eq!(
            c.query_row("SELECT count(*) FROM tech", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            4
        );
        stop.store(true, std::sync::atomic::Ordering::Release);
        assert!(refresh_technical(&mut c, &p, &mut |_, _, _| {}, &stop).is_err());
        assert_eq!(
            c.query_row("SELECT count(*) FROM tech", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            4
        );
        std::fs::remove_file(p).unwrap();
    }
}
