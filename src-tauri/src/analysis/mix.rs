//! Deterministic, local metadata-only playlist suggestions. No playback,
//! streaming API, account operation, or external service is performed.
use super::retention::{base_cols, col, day, load, norm, part, scope, stat, Track, DAY, DORMANT};
use super::technical::Answer;
use rusqlite::Connection;
use serde_json::{json, Value};
use std::collections::{BTreeMap, VecDeque};
const BUCKETS: [&str; 3] = ["familiar", "new", "rediscovery"];
const LABELS: [&str; 3] = ["既聴", "URI未記録", "再発掘"];
const KEYS: [&str; 3] = ["data.mix.familiar", "data.mix.new", "data.mix.rediscovery"];
const NOTE:&str="主履歴の正再生を既聴、90日以上空いた正再生URIを再発掘とし、保存・プレイリスト・推薦にある厳密URIで全履歴と補助ログに記録がなく同名照合保留でもないものだけを未記録候補にします。0ms/時間不明は正再生ではなく、未記録ともみなしません。名義は表示表記ベースで上限を適用し、名称不明候補と最近N日以内の正再生を除外します。過去時点指定時は日付不明の保存・現行プレイリストを一切使用しません。比率は最大剰余法で整数化。候補不足・名義上限を理由に別枠へ振り替えず不足を表示します。結果は履歴の実測・明示的ルール・seedから作るローカル候補で、音響的な類似性や実際の未聴を保証せず、Spotifyのアカウント・再生を変更しません。";
type R<T> = Result<T, String>;
struct Options {
    count: usize,
    pct: [usize; 3],
    cap: usize,
    recent: i64,
    seed: String,
}
impl Options {
    fn parse(o: &Value) -> R<Self> {
        fn number(o: &Value, key: &str, default: usize, min: usize, max: usize) -> R<usize> {
            match o.get(key) {
                None | Some(Value::Null) => Ok(default),
                Some(v) => v
                    .as_u64()
                    .and_then(|n| usize::try_from(n).ok())
                    .filter(|n| (*n >= min) && (*n <= max))
                    .ok_or("data.mix.invalidOptions".into()),
            }
        }
        let count = number(o, "count", 30, 10, 100)?;
        let pct = [
            number(o, "familiarPct", 50, 0, 100)?,
            number(o, "newPct", 25, 0, 100)?,
            number(o, "rediscoveryPct", 25, 0, 100)?,
        ];
        if pct.iter().sum::<usize>() != 100 {
            return Err("data.mix.invalidRatio".into());
        }
        let cap = number(o, "artistCap", 2, 1, 10)?;
        let recent = number(o, "recentDays", 7, 0, 365)? as i64;
        let seed = match o.get("seed") {
            None | Some(Value::Null) => "atlas".to_string(),
            Some(Value::String(s))
                if !s.is_empty() && s.chars().count() <= 64 && !s.chars().any(char::is_control) =>
            {
                s.clone()
            }
            _ => return Err("data.mix.invalidSeed".into()),
        };
        Ok(Self {
            count,
            pct,
            cap,
            recent,
            seed,
        })
    }
    fn quota(&self) -> [usize; 3] {
        let mut q = self.pct.map(|p| self.count * p / 100);
        let mut indices = [0, 1, 2];
        indices.sort_by_key(|&i| (std::cmp::Reverse(self.count * self.pct[i] % 100), i));
        let remaining = self.count - q.iter().sum::<usize>();
        for &i in indices.iter().take(remaining) {
            q[i] += 1
        }
        q
    }
}
#[derive(Default)]
struct Excluded {
    unnamed: u64,
    ambiguous: u64,
    recorded_nonpositive: u64,
    secondary_positive: u64,
    recent: u64,
    no_coverage: u64,
}
struct Candidate<'a> {
    uri: &'a str,
    t: &'a Track,
    artist: String,
    bucket: usize,
    score: i64,
    rank: i64,
    tie: u64,
    gap: i64,
    affinity: u64,
}
fn hash(seed: &str, uri: &str) -> u64 {
    // Stable FNV-1a across processes/platforms. Used only for deterministic ordering.
    seed.as_bytes()
        .iter()
        .chain([0u8].iter())
        .chain(uri.as_bytes())
        .fold(14695981039346656037u64, |h, b| {
            (h ^ u64::from(*b)).wrapping_mul(1099511628211)
        })
}
fn order(a: &Candidate, b: &Candidate) -> std::cmp::Ordering {
    b.rank
        .cmp(&a.rank)
        .then_with(|| a.tie.cmp(&b.tie))
        .then_with(|| a.uri.cmp(b.uri))
}
/// A bounded max-flow allocation maximizes fulfilled bucket slots under the global
/// artist cap. Back edges let scarce buckets displace high-ranked common candidates
/// rather than falsely report an avoidable shortage. It never exceeds requested quotas.
#[derive(Clone, Copy)]
struct Edge {
    to: usize,
    rev: usize,
    cap: usize,
}
struct Flow {
    edges: Vec<Vec<Edge>>,
}
impl Flow {
    fn new(n: usize) -> Self {
        Self {
            edges: vec![Vec::new(); n],
        }
    }
    fn edge(&mut self, u: usize, v: usize, cap: usize) -> usize {
        let i = self.edges[u].len();
        let j = self.edges[v].len();
        self.edges[u].push(Edge { to: v, rev: j, cap });
        self.edges[v].push(Edge {
            to: u,
            rev: i,
            cap: 0,
        });
        i
    }
    fn run(&mut self, source: usize, sink: usize, limit: usize) {
        let n = self.edges.len();
        let mut sent = 0;
        while sent < limit {
            let mut prev = vec![None; n];
            let mut q = VecDeque::from([source]);
            prev[source] = Some((source, 0));
            'bfs: while let Some(u) = q.pop_front() {
                for (i, e) in self.edges[u].iter().enumerate() {
                    if e.cap > 0 && prev[e.to].is_none() {
                        prev[e.to] = Some((u, i));
                        if e.to == sink {
                            break 'bfs;
                        }
                        q.push_back(e.to);
                    }
                }
            }
            if prev[sink].is_none() {
                break;
            }
            let mut amount = limit - sent;
            let mut v = sink;
            while v != source {
                let (u, i) = prev[v].unwrap();
                amount = amount.min(self.edges[u][i].cap);
                v = u
            }
            v = sink;
            while v != source {
                let (u, i) = prev[v].unwrap();
                let e = self.edges[u][i];
                self.edges[u][i].cap -= amount;
                self.edges[v][e.rev].cap += amount;
                v = u
            }
            sent += amount;
        }
    }
}
fn allocate(candidates: &[Candidate], quota: [usize; 3], cap: usize) -> [Vec<usize>; 3] {
    let mut by: [BTreeMap<&str, Vec<usize>>; 3] = Default::default();
    let mut artist_ids = BTreeMap::new();
    for (i, c) in candidates.iter().enumerate() {
        if quota[c.bucket] > 0 {
            let next = artist_ids.len() + 4;
            artist_ids.entry(c.artist.as_str()).or_insert(next);
            by[c.bucket].entry(c.artist.as_str()).or_default().push(i);
        }
    }
    let sink = artist_ids.len() + 4;
    let mut f = Flow::new(sink + 1);
    let mut buckets = [0, 1, 2];
    buckets.sort_by_key(|&i| (by[i].len(), i)); // scarce buckets first
    for b in buckets {
        f.edge(0, b + 1, quota[b]);
    }
    for &node in artist_ids.values() {
        f.edge(node, sink, cap);
    }
    let mut tracked: Vec<(usize, usize, usize, Vec<usize>)> = Vec::new();
    for b in 0..3 {
        let mut artists = by[b].iter_mut().collect::<Vec<_>>();
        for (_, list) in &mut artists {
            list.sort_by(|&i, &j| order(&candidates[i], &candidates[j]));
        }
        artists.sort_by(|(ka, a), (kb, b)| {
            order(&candidates[a[0]], &candidates[b[0]]).then_with(|| ka.cmp(kb))
        });
        for (a, list) in artists {
            let edge_cap = cap.min(list.len());
            let i = f.edge(b + 1, artist_ids[*a], edge_cap);
            tracked.push((
                b,
                i,
                edge_cap,
                list.iter().take(edge_cap).copied().collect(),
            ));
        }
    }
    f.run(0, sink, quota.iter().sum());
    let mut out: [Vec<usize>; 3] = Default::default();
    for (b, i, initial, list) in tracked {
        let used = initial - f.edges[b + 1][i].cap;
        out[b].extend(list.iter().take(used).copied())
    }
    for x in &mut out {
        x.sort_by(|&i, &j| order(&candidates[i], &candidates[j]));
    }
    out
}
fn counts(values: [usize; 3]) -> Value {
    json!({"familiar":values[0],"new":values[1],"rediscovery":values[2]})
}
fn interleave(candidates: &[Candidate], selected: &[Vec<usize>; 3]) -> Vec<usize> {
    let target = selected.each_ref().map(Vec::len);
    let total = target.iter().sum::<usize>();
    let mut used = [0usize; 3];
    let mut pending = (*selected).clone();
    let mut out = Vec::new();
    let mut prev: Option<&str> = None;
    for step in 0..total {
        let mut choices = (0..3)
            .filter(|&i| !pending[i].is_empty())
            .collect::<Vec<_>>();
        choices.sort_by_key(|&i| {
            (
                std::cmp::Reverse(
                    (step as i64 + 1) * target[i] as i64 - used[i] as i64 * total as i64,
                ),
                i,
            )
        });
        let Some(b) = choices
            .iter()
            .find(|&&i| {
                pending[i]
                    .iter()
                    .any(|&n| Some(candidates[n].artist.as_str()) != prev)
            })
            .copied()
            .or_else(|| choices.first().copied())
        else {
            break;
        };
        let j = pending[b]
            .iter()
            .position(|&n| Some(candidates[n].artist.as_str()) != prev)
            .unwrap_or(0);
        let n = pending[b].remove(j);
        used[b] += 1;
        prev = Some(&candidates[n].artist);
        out.push(n);
    }
    out
}
fn reason(c: &Candidate) -> (String, Vec<Value>) {
    let t = c.t;
    let listens = t.positive.len();
    let mut fragments = Vec::new();
    let mut parts = Vec::new();
    let mut add = |key: &str, text: String, p: Value| {
        parts.push(part(key, &text, p));
        fragments.push(text)
    };
    if c.bucket == 1 {
        if t.saved {
            add("data.discovery.savedReason", "保存済み".into(), json!({}));
        }
        if t.playlist {
            add(
                "data.discovery.playlistReason",
                "リストに収録".into(),
                json!({}),
            );
        }
        if !t.recs.is_empty() {
            let rec = t.rec_count();
            let channels = t.recs.len();
            add(
                "data.discovery.recommendReason",
                format!("推薦に{rec}枠・{channels}種類で掲載"),
                json!({"rec":rec,"channels":channels}),
            );
        }
        if c.affinity > 0 {
            add(
                "data.mix.affinity",
                format!("同名義の主履歴正再生{}件", c.affinity),
                json!({"count":c.affinity}),
            );
        }
        add(
            "data.mix.exactNew",
            "全履歴・補助ログでURI未記録、同名照合保留なし".into(),
            json!({}),
        );
    } else {
        add(
            "data.mix.positiveReason",
            format!("主履歴の正再生{listens}件"),
            json!({"count":listens}),
        );
        add(
            "data.mix.gapReason",
            format!("最後の正再生記録から{}日", c.gap),
            json!({"days":c.gap}),
        );
        if t.skip_known > 0 {
            add(
                "data.mix.skipReason",
                format!("有効なスキップ記録のうち{}/{}件", t.skipped, t.skip_known),
                json!({"skipped":t.skipped,"known":t.skip_known}),
            );
        }
    }
    (fragments.join(" / "), parts)
}
pub(super) fn query(c: &Connection, o: &Value) -> Answer {
    let opt = Options::parse(o)?;
    let s = scope(o)?;
    let d = load(c, &s, true, true)?;
    let reference = d.last;
    let mut artist_plays: BTreeMap<String, u64> = BTreeMap::new();
    for t in d.tracks.values() {
        if let Some(a) = t.meta.artist.as_deref() {
            *artist_plays.entry(norm(a)).or_default() += t.positive.len() as u64;
        }
    }
    let mut excluded = Excluded::default();
    let mut candidates = Vec::new();
    let mut pool = [0usize; 3];
    for (u, t) in &d.tracks {
        let is_played = !t.positive.is_empty();
        if !is_played && !t.candidate() {
            continue;
        }
        if !is_played && t.recorded() {
            if t.last_any_positive().is_some() {
                excluded.secondary_positive += 1
            } else {
                excluded.recorded_nonpositive += 1
            }
            continue;
        }
        if !is_played && t.ambiguous() {
            excluded.ambiguous += 1;
            continue;
        }
        if !t.meta.named() {
            excluded.unnamed += 1;
            continue;
        }
        if !is_played && d.known_positive == 0 {
            excluded.no_coverage += 1;
            continue;
        }
        let gap = match (reference, t.last_any_positive()) {
            (Some(r), Some(last)) => r.saturating_sub(last).max(0) / DAY,
            _ => 0,
        };
        // Exclude recent positive evidence across all known sources; zero/unknown duration
        // is neither affirmative listening nor evidence of absence.
        if is_played
            && opt.recent > 0
            && reference
                .zip(t.last_any_positive())
                .is_some_and(|(r, last)| r.saturating_sub(last) <= opt.recent * DAY)
        {
            excluded.recent += 1;
            continue;
        }
        let bucket = if is_played {
            if gap >= DORMANT / DAY {
                2
            } else {
                0
            }
        } else {
            1
        };
        let artist = norm(t.meta.artist.as_deref().unwrap());
        let affinity = artist_plays.get(&artist).copied().unwrap_or(0);
        let score = if bucket == 1 {
            i64::from(t.saved) * 30
                + i64::from(t.playlist) * 20
                + (t.rec_count().min(3) * 10 + t.recs.len().min(4) as u64 * 5 + affinity.min(10))
                    as i64
        } else {
            let base = t.positive.len().min(20) as i64 * 10;
            let skip_penalty = if t.skip_known == 0 {
                0
            } else {
                (20 * t.skipped / t.skip_known) as i64
            };
            base - skip_penalty
                + if bucket == 2 {
                    gap.min(365) / 10
                } else {
                    (30 - gap).clamp(0, 30)
                }
        };
        let tie = hash(&opt.seed, u);
        let rank = score * 100 + (tie % 100) as i64;
        pool[bucket] += 1;
        candidates.push(Candidate {
            uri: u,
            t,
            artist,
            bucket,
            score,
            rank,
            tie,
            gap,
            affinity,
        });
    }
    let quota = opt.quota();
    let selected = allocate(&candidates, quota, opt.cap);
    let actual = selected.each_ref().map(Vec::len);
    let shortfall = std::array::from_fn(|i| quota[i] - actual[i]);
    let mut marks = c
        .prepare("SELECT EXISTS(SELECT 1 FROM marks WHERE key=?1)")
        .map_err(super::technical::failure)?;
    let ordered = interleave(&candidates, &selected);
    let mut rows = Vec::with_capacity(ordered.len());
    for (position, i) in ordered.into_iter().enumerate() {
        let cand = &candidates[i];
        let t = cand.t;
        let mut row = t.row(cand.uri);
        let (why, parts) = reason(cand);
        let mut sources = Vec::new();
        let mut src_parts = Vec::new();
        if cand.bucket == 1 {
            for (enabled, ja, key) in [
                (t.saved, "保存", "data.discovery.saved"),
                (t.playlist, "プレイリスト", "data.discovery.playlist"),
                (
                    !t.recs.is_empty(),
                    "推薦ログ",
                    "data.discovery.recommendations",
                ),
            ] {
                if enabled {
                    sources.push(ja);
                    src_parts.push(part(key, ja, json!({})))
                }
            }
        } else {
            sources.push("主履歴");
            src_parts.push(part("data.tech.history", "主履歴", json!({})))
        }
        row["position"] = json!(position + 1);
        row["bucket"] = json!(BUCKETS[cand.bucket]);
        row["bucketLabel"] = json!(LABELS[cand.bucket]);
        row["bucketLabelKey"] = json!(KEYS[cand.bucket]);
        row["score"] = json!(cand.score);
        row["reason"] = json!(why);
        row["reasonParts"] = json!(parts);
        row["reasonSeparator"] = json!(" / ");
        row["source"] = json!(sources.join("・"));
        row["sourceParts"] = json!(src_parts);
        row["sourceSeparator"] = json!(" · ");
        row["marked"] = json!(marks
            .query_row([cand.uri], |r| r.get::<_, bool>(0))
            .map_err(super::technical::failure)?);
        rows.push(row);
    }
    let mut cols = vec![
        col("position", "順番", "data.mix.position"),
        col("bucketLabel", "候補枠", "data.mix.bucket"),
    ];
    cols.extend(base_cols());
    cols.extend([
        col("source", "ローカルの根拠", "data.discovery.evidence"),
        col("reason", "選んだ理由", "data.discovery.reason"),
        col("score", "ルール点", "data.discovery.score"),
        col("uri", "録音のURI", "data.discovery.uri"),
    ]);
    let total = rows.len();
    let mut summary = vec![
        stat("希望曲数", "data.mix.requested", opt.count as u64),
        stat("選出曲数", "data.mix.actual", total as u64),
        stat("候補不足", "data.mix.shortfall", (opt.count - total) as u64),
        stat("既聴", "data.mix.familiar", actual[0] as u64),
        stat("URI未記録", "data.mix.new", actual[1] as u64),
        stat("再発掘", "data.mix.rediscovery", actual[2] as u64),
    ];
    // These six values count unique candidate tracks, not playback events.
    for item in &mut summary {
        item["unit"] = json!("曲");
        item["unitKey"] = json!("data.listening.unit.tracks");
    }
    Ok(
        json!({"view":"mix","columns":cols,"rows":rows,"total":total,"offset":0,"limit":opt.count,"summary":summary,"coverage":d.coverage(),
       "mix":{"seed":opt.seed,"reference":reference.and_then(day),"requested":counts(quota),"actual":counts(actual),"shortfall":counts(shortfall),"pool":counts(pool),
          "artistCap":opt.cap,"recentDays":opt.recent,"historical":s.historical,
          "excluded":{"unknownMetadata":excluded.unnamed,"ambiguous":excluded.ambiguous,"recordedNonpositive":excluded.recorded_nonpositive,"secondaryPositive":excluded.secondary_positive,"recent":excluded.recent,"noCoverage":excluded.no_coverage}},
       "note":NOTE,"noteKey":"data.mix.note"}),
    )
}

#[cfg(test)]
mod tests {
    use super::super::retention::tests::{aux, db, id, play, rec, save, START};
    use super::*;
    #[test]
    fn ratio_determinism_artist_cap_and_unknowns() {
        let c = db();
        for n in 1..=8 {
            play(
                &c,
                Some(n),
                "extended",
                100 - n,
                Some(100),
                "familiar",
                &format!("f{n}"),
            );
        }
        for n in 20..=25 {
            play(
                &c,
                Some(n),
                "extended",
                0,
                Some(100),
                "old",
                &format!("o{n}"),
            );
        }
        for n in 30..=35 {
            save(&c, n, "new", &format!("n{n}"));
            rec(&c, n, "daylist", 90)
        }
        save(&c, 40, "title-x", "x");
        play(&c, None, "account", 1, Some(0), "title-x", "x");
        save(&c, 41, "zero", "z");
        play(&c, Some(41), "extended", 90, Some(0), "zero", "z");
        save(&c, 42, "unknown-duration", "z");
        aux(&c, 42, 91, None);
        save(&c, 43, "aux positive", "z");
        aux(&c, 43, 91, Some(1));
        rec(&c, 44, "dj", 90); // no name, cannot guarantee cap
        save(&c, 45, "video-only", "video");
        c.execute("INSERT INTO plays(source,ts,ms,media,uri,title,artist) VALUES('extended',?,200,'video',?,'video-only','video')",rusqlite::params![START+DAY,id(45)]).unwrap();
        play(&c, Some(99), "extended", 110, Some(100), "tail", "tail");
        play(
            &c,
            Some(98),
            "extended",
            108,
            Some(100),
            "inclusive boundary",
            "recent",
        );
        let opts = json!({"count":10,"familiarPct":40,"newPct":30,"rediscoveryPct":30,"artistCap":1,"recentDays":2,"seed":"repeatable"});
        let a = query(&c, &opts).unwrap();
        let b = query(&c, &opts).unwrap();
        assert_eq!(a, b);
        assert_eq!(a["total"], 10);
        assert_eq!(
            a["mix"]["requested"],
            json!({"familiar":4,"new":3,"rediscovery":3})
        );
        assert_eq!(a["mix"]["actual"], a["mix"]["requested"]);
        assert_eq!(a["mix"]["excluded"]["ambiguous"], 1);
        assert_eq!(a["mix"]["excluded"]["recordedNonpositive"], 3);
        assert_eq!(a["mix"]["excluded"]["secondaryPositive"], 1);
        assert!(a["mix"]["excluded"]["unknownMetadata"].as_u64().unwrap() > 0);
        let mut seen = std::collections::BTreeSet::new();
        let mut artists = std::collections::BTreeSet::new();
        for (i, r) in a["rows"].as_array().unwrap().iter().enumerate() {
            assert_eq!(r["position"], i + 1);
            assert!(seen.insert(r["uri"].as_str().unwrap()));
            assert!(artists.insert(r["artist"].as_str().unwrap()));
            assert!(r["reasonParts"].as_array().unwrap().len() > 1);
        }
        assert!(!a["rows"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["uri"] == id(99)));
        assert!(!a["rows"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["uri"] == id(45) || r["uri"] == id(98)));
        assert_eq!(a["mix"]["excluded"]["recent"], 2);
        let historical=query(&c,&json!({"count":10,"newPct":100,"familiarPct":0,"rediscoveryPct":0,"asOf":day(START+100*DAY)})).unwrap();
        assert_eq!(historical["mix"]["actual"]["new"], 0);
        assert_eq!(historical["mix"]["shortfall"]["new"], 10);
        assert_eq!(historical["mix"]["historical"], true);
    }
    #[test]
    fn allocation_repairs_scarce_bucket_and_does_not_relax_quota() {
        let t = Track::default();
        let mk = |uri: &'static str, a: &str, b: usize, rank: i64| Candidate {
            uri,
            t: &t,
            artist: a.into(),
            bucket: b,
            score: rank,
            rank,
            tie: 0,
            gap: 0,
            affinity: 0,
        };
        let cand = [
            mk("a1", "shared", 0, 100),
            mk("b1", "different", 0, 1),
            mk("a2", "shared", 1, 5),
        ];
        let got = allocate(&cand, [1, 1, 0], 1);
        assert_eq!(got, [vec![1], vec![2], vec![]]);
        let got = allocate(&cand, [1, 2, 0], 1);
        assert_eq!(got[0].len(), 1);
        assert_eq!(got[1].len(), 1);
        assert_eq!(got[2].len(), 0);
        assert_eq!(
            Options::parse(&json!({"count":11,"familiarPct":33,"newPct":33,"rediscoveryPct":34}))
                .unwrap()
                .quota(),
            [4, 3, 4]
        );
        for bad in [
            json!({"count":101}),
            json!({"familiarPct":50,"newPct":51}),
            json!({"artistCap":0}),
            json!({"recentDays":-1}),
            json!({"seed":5}),
        ] {
            assert!(Options::parse(&bad).is_err());
        }
    }
    #[test]
    fn hundred_thousand_records_bounded_results_and_no_snapshot_leak() {
        let c = db();
        c.execute_batch("WITH RECURSIVE k(i) AS(VALUES(1) UNION ALL SELECT i+1 FROM k WHERE i<100000) INSERT INTO plays(source,ts,ms,media,uri,title,artist,skipped)
          SELECT 'extended',1700000000+i*10,1234,'music',printf('spotify:track:%022d',i%5000),printf('Track %d',i%5000),printf('Artist %d',i%200),i%2 FROM k").unwrap();
        for n in 6000..6100 {
            save(&c, n, "candidate", &format!("new{n}"))
        }
        let m=query(&c,&json!({"count":100,"familiarPct":50,"newPct":50,"rediscoveryPct":0,"artistCap":1,"recentDays":0})).unwrap();
        assert_eq!(m["total"], 100);
        assert_eq!(m["mix"]["actual"]["new"], 50);
        let r = super::super::retention::query(&c, &json!({"section":"discoveries","limit":12}))
            .unwrap();
        assert_eq!(r["total"], 5000);
        assert_eq!(r["rows"].as_array().unwrap().len(), 12);
        assert_eq!(r["coverage"]["knownPositive"], 100000);
        let past=query(&c,&json!({"count":10,"familiarPct":0,"newPct":100,"rediscoveryPct":0,"asOf":"2023-11-15"})).unwrap();
        assert_eq!(past["total"], 0);
        assert!(!past.to_string().contains("candidate"));
    }
}
