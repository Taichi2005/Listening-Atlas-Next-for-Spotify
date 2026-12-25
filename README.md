![Listening Atlas Next — a field guide to your listening history](docs/atlas-cover.svg)

# Listening Atlas Next

[English](README.md) · [日本語](docs/readme/README.ja.md) · [简体中文](docs/readme/README.zh-CN.md) · [繁體中文](docs/readme/README.zh-TW.md) · [한국어](docs/readme/README.ko.md)

**Rediscover the music you have listened to.** Turn your Spotify data export into an interactive, private listening archive on your computer. Explore the rhythm of your days, the tracks you return to and the details behind every recorded play. No Spotify account connection or API key is required.

`v0.6.2 · Preview 10` · `5 UI languages` · `Windows / macOS / Linux`

**[Download Preview 10 →](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/tag/atlas-next-v0.6.2-preview.10)** · [All releases](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases) · [Quick start](#get-started) · [Explore the app](#explore-the-app) · [Privacy](#privacy-and-storage)

![Overview in English, using a synthetic five-language test profile](docs/demo-language-en.png)

*All screenshots use fictional data and original test imagery. They contain no actual user's Spotify history or cover artwork fetched from an external service.*

## Download

Choose the ZIP for your operating system. The **Source code** archives on GitHub are for development and do not contain the app.

| Platform | Preview 10 assets | Open after extracting |
| --- | --- | --- |
| **Windows · x64** | [Windows ZIP](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.6.2-preview.10/Listening-Atlas-Next-0.6.2-Windows-x64.zip) · [Windows SHA-256](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.6.2-preview.10/Listening-Atlas-Next-0.6.2-Windows-x64.zip.sha256) | `Listening Atlas Next.exe` (requires WebView2 Runtime) |
| **macOS · Apple Silicon** | [macOS ZIP](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.6.2-preview.10/Listening-Atlas-Next-0.6.2-macOS-arm64.zip) · [macOS SHA-256](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.6.2-preview.10/Listening-Atlas-Next-0.6.2-macOS-arm64.zip.sha256) | Move the `.app` to Applications. Apple Silicon only; the binary specifies macOS 11.0 as its minimum. |
| **Ubuntu 24.04 · x64** | [Linux ZIP](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.6.2-preview.10/Listening-Atlas-Next-0.6.2-Linux-x64.zip) · [Linux SHA-256](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/download/atlas-next-v0.6.2-preview.10/Listening-Atlas-Next-0.6.2-Linux-x64.zip.sha256) | Install the `.deb` using your package installer (requires glibc 2.39, GTK 3 and WebKitGTK 4.1). |

See the [release notes](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases/tag/atlas-next-v0.6.2-preview.10) for the exact verification scope and OS requirements.

> [!IMPORTANT]
> This is a preview. The Windows executable and Linux package are unsigned. The macOS app has an ad-hoc signature only, without Developer ID signing or notarization. Windows desktop GUI operation has been tested. GUI launch on physical macOS and Linux desktops remains unverified. Preview 7's Linux CI verified a 25-second synthetic launch on a virtual display (Xvfb) and SQLite `quick_check` for an empty profile, which is not a physical desktop test. **Do not disable your operating system's security protections.**

<details>
<summary>Verify the downloaded ZIP</summary>

Compare the 64-character SHA-256 hash with the value in its matching `.zip.sha256` file from the same release.

| OS | Command |
| --- | --- |
| Windows (PowerShell) | `Get-FileHash -Algorithm SHA256 "filename.zip"` |
| macOS | `shasum -a 256 "filename.zip"` |
| Linux | `sha256sum "filename.zip"` |

Do not open a file if the hashes differ. Checksum verification detects damage or a mismatched file; it is not a substitute for developer signing.

</details>

## Get started

1. **Request your Spotify data.** Open [Spotify account privacy](https://www.spotify.com/account/privacy/) and request the data packages you need. Preparation may take **days to weeks**.
2. **Create a profile.** Give it a local name in Next. Use separate profiles for different accounts or family members.
3. **Import ZIP.** Select the original ZIP files you received, without extracting them. Import up to three at once, or start with just one. The original ZIPs remain unchanged.

| What you want to explore | Spotify export |
| --- | --- |
| Long-term listening patterns and music you once loved | **Extended streaming history.** The app can show only the records Spotify provides. |
| Saved music, playlists, ordinary streaming history | **Account data.** Official yearly summaries can be viewed where supplied. |
| File selection bitrate, connection and output routes | **Technical log information.** Recorded fields depend on the listening environment. |

You can add another type of export later. Ordinary ZIP import rejects a second import of the same type; use a new profile for a different account, or **Preview history update** to append verified records to the same profile. Since v0.4, you can explicitly update only official Wrapped data or technical metrics within an existing profile. When extended history is available, it is the primary history for listening analysis; it is never added to ordinary history.

[Spotify's official guide to your data](https://support.spotify.com/us/article/understanding-your-data/)

<details>
<summary>Update an existing profile without replacing listening history</summary>

First confirm that the source data belongs to the same account. Next does not verify account ownership from a ZIP. Back up the profile data folder before updating.

- **History update (v0.6):** select a new Account or Extended history ZIP of an already imported type. Preview old/new coverage, incoming, additions, duplicates, ambiguous/held and retained records before confirming. Exact-second canonical media URI, media type and duration are matched as a multiset (including repeated occurrences); incomplete/coarse or conflicting matches in overlap are held, not guessed. Older history is never removed and ordinary/extended sources are never added together. The preview expires after 30 minutes and is used only once; the ZIP and database are rechecked when applying. A changed input, cancellation before commit or failed write rolls back. Only history is updated; other Account data requires its separate update/import procedure. Same-account ownership cannot be verified automatically. Unmatched Account records inside the previously observed minute range are held conservatively; records outside it can be appended if unambiguous. Existing Extended rows from older versions use stored UTC seconds; the original subsecond precision cannot be recovered.
- **Yearly review:** use **Add / update official Wrapped** with the Account ZIP or a standalone `WrappedYYYY.json`. Only official rows for years in the selected source are replaced. Other years, playback history, personal notes, marks and images are preserved. Where an official yearly summary is unavailable, personal notes and independent analysis remain separate.
- **Technical data:** choose **Update metrics from the same technical ZIP** using the original technical export. Supported measurements, such as device OS, bytes by connection type and duration, can be added. Next checks the previously normalized technical events (including order and duplicates) and all recommendation records (including duplicates), rejecting nonmatching data. This does not establish ownership or byte-for-byte identity of the ZIP. Existing event IDs, records and other sources are preserved.
- All three updates are transactional. An error or cancellation before confirmation leaves the existing data intact. Source ZIPs are never modified.

</details>

### Language

Select your language in the app: **Japanese, English, Simplified Chinese, Traditional Chinese or Korean**. Japanese is the initial default. The automatic setting follows the environment's language, falling back to Japanese if it is unsupported. Language changes only the interface; your preference is saved.

Track, artist, album and playlist names, personal notes and original data supplied by Spotify are not translated. The aggregation boundaries (JST), listening time, play counts, ranks, cover-art consent and saved profiles are unchanged. The duplicate-launch and storage-location warnings before WebView loads preferences display all five languages together. OS-provided file dialogs and date-picker calendars may follow the system language.

[Language guide](docs/languages.md)

<details>
<summary>Compare the five interface languages</summary>

These Windows screenshots use the same fictional profile and aggregation conditions.

| 日本語 | English |
| --- | --- |
| ![Japanese overview](docs/demo-language-ja.png) | ![English overview](docs/demo-language-en.png) |
| **简体中文** | **繁體中文** |
| ![Simplified Chinese overview](docs/demo-language-zh-cn.png) | ![Traditional Chinese overview](docs/demo-language-zh-tw.png) |
| **한국어** | |
| ![Korean overview](docs/demo-language-ko.png) | |

</details>

## Explore the app

Preview 7 (v0.5.0) adds five-language interface text, dates and numbers, analysis labels, progress messages, errors and native file selection. Track, artist, album and individual playback details, separate yearly summaries, expanded technical charts and the zoomable listening timeline from earlier Next releases remain available.

### New in Preview 8 · six local tools

| Tool | What it does |
| --- | --- |
| **Listening habits** | Weekday × hour heatmap (JST), observed days and recorded listening streaks, bounded calendar and session table. The recorded end time is used for the whole duration; sessions split at a configurable 5–240 minute gap between positive-duration event end times, not inferred continuous playback. |
| **Atlas Studio** | Turn any selected period into a listening receipt, favorite-track/artist card or summary image. Preview every image before saving. Recorded track/artist/album names are shown by default and can be hidden; dates are hidden by default; profile names and identifiers are never included. Export PNG in square, portrait or landscape; no artwork retrieval or automatic sharing. |
| **Discovery retention** | Separate first recorded positive plays, later observations after a recommendation, and returns after a 90-day gap. 30/90-day (and recommendation-window) rates show eligible observations and incomplete coverage; they do not prove first-ever listening, preference or causation. |
| **Time Machine** | Compare the same ISO week last year (Monday-start and matching weekday cutoff), previous period, or any two JST periods. View comparable totals, rank changes and separate trends. Missing coverage is not zero; a new/out-of-ranking entry is relative to the selected periods, not first-ever listening. |
| **Mix Studio** | Choose 10–100 local track candidates, ratios of known, unrecorded and rediscovered tracks (90-day gap), artist cap, recent exclusion and a seed. The same inputs and profile reproduce the list. Shortages remain visible rather than substituting other buckets. Save a UTF-8 CSV or URI text list, not a Spotify playlist. |
| **Safe history update** | Preview a same-account export and confirm only unambiguous additions. Keep existing history IDs, marks, notes, official summaries, images, other sources and settings. No changes to Spotify or original ZIPs. |

Retention excludes unresolved non-hits when a follow-up window has unknown-URI positive plays. Non-music rows with a canonical track URI count as record evidence, not positive music affinity. Retention and Mix report an explicit limit error rather than silently truncate if they exceed 200,000 distinct track URIs or name-matching keys (each), 2,000,000 positive primary events, or 96 MiB of retained strings.

These are descriptive analyses and rule-based suggestions from imported data. They neither play nor generate music. New features work with online art disabled. Images/lists are written only when you choose a save destination, with no automatic upload or external sharing; use an unsynced private folder if you want the files to stay on this computer. Existing destination files are never overwritten. Exported images/lists can contain whatever listening details you selected, so review them before sharing. CSV formula-like text is escaped for spreadsheet safety.


<details>
<summary>Listening habits and Time Machine</summary>

![Listening habits, anonymous example](docs/demo-habits.png)

![Time Machine, anonymous example](docs/demo-time-machine.png)

</details>

<details>
<summary>Discovery retention and Mix Studio</summary>

![Retention rates, anonymous example](docs/demo-retention.png)

![Mix Studio candidate list, anonymous example](docs/demo-mix.png)

</details>

<details>
<summary>Atlas Studio and safe history update</summary>

![Studio preview with fictional recorded track names shown and dates hidden](docs/demo-studio.png)

![Locally saved anonymous listening receipt](docs/demo-studio-receipt.png)

![Anonymous landscape summary](docs/demo-studio-card.png)

![Safe update preview, synthetic ZIP](docs/demo-history-update.png)

</details>

| View | Use it to |
| --- | --- |
| **Overview** | See monthly, weekly and daily charts, top tracks and artists within the selected dates and coverage of each history source. |
| **Rankings** | Compare listening time, positive-duration plays, plays of at least 30 seconds, repeat listening days and saved status. Open listening details. |
| **Playback history** | Find a play by date or title. Inspect event source, state and reasons separately from track totals. Times are in JST. |
| **Library** | Browse saved items. Saving a track does not count as playing it. |
| **Playlist** | Browse original playlist names, search names or tracks, and inspect tracks in their stored order. |
| **Yearly review** | Compare official Wrapped data, your own confirmed notes and Next's calendar-year analysis without mixing them. |
| **Discover** | Find saved, playlist or recommendation-log candidates without matching playback records, and songs you may want to revisit. See why each candidate appears. |
| **Technical data** | Compare observed bitrate, bytes downloaded, output routes and other metrics with their units, counts, denominators and missing values. |

<details>
<summary>See the overview dashboard</summary>

![Synthetic v0.4 overview with listening totals, top items, source coverage and full-range rail](docs/demo-dashboard.png)

</details>

### From years to days

![Monthly listening over the full range above; a daily drill-down for February 2024 below. The monthly range rail remains visible.](docs/demo-overview.png)

*Zoomed timeline example from v0.3, still available in the current release.*

The **30 days** and **90 days** buttons count backwards from today. If an older export has no recent events, use **Last 30 recorded days** or **Last 90 recorded days**, based on your latest recorded date.

1. Drag either handle of the **Full-range rail (monthly)** in Overview. Move the selection or use Ctrl + the mouse wheel to adjust it.
2. Select a monthly or weekly bar or label to see the days that fall within both the active zoom range and date filter.
3. For keyboard access, specify the dates and **Granularity**, then choose **Show range**. You can also select a month or week and choose **View daily** from the controls or details table.
4. Choose **Previous range** to step back or **Reset to full range** to return to the full range under the current date and media filters.

Automatic granularity uses daily buckets for up to 62 days, weekly for 63–126 days (weeks begin on Monday), and monthly for 127 days or more. Aggregation uses Japan Standard Time; playback is not apportioned across midnight. Actual 0 ms records, no records, out-of-coverage dates and unknown duration are distinct. Missing durations are never filled with zero; a partially known bucket totals only the known durations.

### Preview 10 · restore original playlist names

New Account Data imports preserve playlist names, including separate lists with the same name and empty lists. Original text is not translated. A numbered fallback is shown only when the name was not provided or an older profile has not restored its metadata.

For older profiles, open Playlist and choose the name-restoration action. Select the original Account Data ZIP from the same account, inspect the counts, confirm the match and explicitly apply. The app compares every previously stored playlist item, all six normalized fields, list ID, order and duplicates before applying; changes, mismatches, cancellation before commit or write failure cannot overwrite the existing lists. Only playlist metadata is restored; playback history, tracks and their order, marks, other sources and settings stay unchanged. An original account cannot be independently verified from the ZIP. Empty lists not evidenced by stored items are held rather than guessed for older profiles. An actual playlist URI is never inferred; no Spotify requests or writes occur.

![Recorded names, separate same-name lists, empty lists and a numbered missing-name fallback (synthetic native screenshot)](docs/demo-playlists.png)

![Original playlist name and local ID, without an invented Spotify link (synthetic native screenshot)](docs/demo-playlist-detail.png)

![Synthetic restoration preview and explicit original-Account confirmation (anonymous mocked UI example)](docs/demo-playlist-restore.png)

### Preview 9 · from a day to its exact recorded time

In Overview, zoom from month or week to day, then select a day bar or the corresponding date control to see the 24-hour listening breakdown and the day's track rankings and chronological playback records. Select an hour to narrow both the rankings and records and show its 60 minute buckets; select a minute for the exact records within that minute. The whole-range rail and outer filters stay intact; Back restores the previous drill level, selection and scroll position. Each record contributes its entire known duration to its logged timestamp (JST, generally the recorded end time), not inferred continuous playback across hour boundaries. A 0 ms record, unknown duration, no recorded events and out-of-coverage time are distinct. Track and individual-play detail remain linked from the selected scope; missing identifiers are not merged by name.

<details>
<summary>See the hourly and minute drill with exact playback records</summary>

![24-hour chart for a synthetic listening day](docs/demo-day-hours.png)

![An hour expanded to minute buckets, with 12:34 selected](docs/demo-day-minutes.png)

![Exact selected minute and known/unknown duration counts](docs/demo-day-selection.png)

![Chronological synthetic playback records, including 0 ms and unknown duration](docs/demo-day-records.png)

</details>

### Listening details

Open a track, artist, album or individual playback event from the history and ranking views. See first and last recorded play, selected-period and all-recorded-history statistics, total time, positive plays, plays of at least 30 seconds, distinct listening days, source evidence, saved and playlist status, and month/year changes.

A valid track URI identifies that track. The exact title/artist/album combination used when an ID is absent is not proof of an identical recording. Individual playback-event details are separate from the track aggregate. Spotify buttons appear only when a valid track, artist or album ID is available and open the official page in your browser only when clicked. The app does not play music.

<details>
<summary>See track and event details</summary>

![Fictional track details with recorded dates, counts, source, saved status, playlist and URI](docs/demo-detail.png)

</details>

### Yearly review

Jump directly to **Official Wrapped**, **History analysis** or **Personal notes** below the year selector. These sections are deliberately separate:

- **Official Wrapped:** displays the supplied ranks and values as recorded. Spotify's official periods and methodology may differ from calendar-year analysis ([how 2025 Wrapped is made](https://newsroom.spotify.com/2025-12-03/how-your-wrapped-is-made/)). An unknown name stays unknown; available rank, ID and value remain visible.
- **History analysis:** Next's calendar-year statistics from the imported primary playback history.
- **Personal notes:** add, edit or remove your own confirmed observations stored in the local profile, even for years without an official export. Notes never overwrite official ranks or values. When a note is attached to an official rank, identifiers must match.

<details>
<summary>How source names and official identifiers are handled</summary>

- Imported local names are used only if a unique match for the same URI can be confirmed. Multiple names for one URI remain unresolved, with the rank, ID and listening details retained.
- Daylist concept terms are shown only as **reference candidates** when the year, exact concept ID and unique mapping match. They are not official genre names.
- 2025 Club and Role codes are explained only when they match names published in Spotify's [Wrapped hub](https://newsroom.spotify.com/2025-wrapped/) and [official Club guide](https://newsroom.spotify.com/2025-12-03/wrapped-clubs-overview/). Unknown codes and other years are not inferred.
- Information absent from the official export, including personal observations recorded from a screenshot, remains a personal note, not an official value.

![Fictional 2025 view separating calendar-year statistics, official data and user-entered genre notes](docs/demo-year.png)

</details>

### Discover

An **Unplayed candidates** result means that the imported records contain no matching play; it does not prove you have never heard that song. Marks are stored only in the current profile.

<details>
<summary>See discovery candidates and reasons</summary>

![Synthetic dark-mode discovery view during an HTTP 429 pause, retaining manual and previously retrieved artwork](docs/demo-discovery.png)

*Mock pause example from v0.2.1. Already retrieved and manually selected images remain visible. The test shortens the wait; real waits are at least 60 seconds, depending on the service and cause.*

</details>

### Technical data

| What to compare | Units and interpretation |
| --- | --- |
| File selection and Wi-Fi/mobile settings | Selected and desired values in **kbps**. Settings do not measure perceived audio quality. |
| Data retrieval | Download events by path and by connection type in **MiB** (1 MiB = 1,048,576 B). These are separate classifications, not an estimate of total network usage or effective transfer speed. |
| Output, device and connection | Counts of output-route segments, device types in the primary history, connection and device-transfer result events, using their respective records. |
| Latency and errors | Durations in **ms** and counts of interruptions, retries, errors and critical flags. The app does not infer causes. |

A composition chart represents 100% of the eligible events, including the unrecorded category. Desired and selected bitrate, OS and routes are compared only when the evidence appears within the same event. Newly supported metrics may be missing in older profiles; use the technical ZIP update procedure to add them.

In **Trends** and **Latency & errors**, change **Technical granularity** between daily, weekly and monthly (JST, Monday-start weeks). Time series show up to the latest 200 periods, respect the date filter and are independent of table search and pagination. A measured zero stays zero; a period without an eligible denominator stays blank. Missing fields in composition charts are included as an unrecorded category. Expand **Chart values and observation denominators** for exact values, observed and eligible counts, missing values, minimum and maximum. Scroll the table horizontally when needed.

Do not treat separately recorded events as one playback without matching evidence, or use settings to infer audible quality, effective speeds or error causes.

<details>
<summary>See chart composition and observation counts</summary>

![Synthetic weekly file-selection bitrate composition; selected data point, observed and eligible counts, unrecorded category and exact table](docs/demo-technical.png)

</details>

## Online cover art

Artwork is optional and initially **off** for each profile. Open **Artwork settings**, then choose **Show online cover art** to match albums in the current page. Your own manually assigned image takes priority.

![Artwork details with a geometric test image, representative-cover explanation and source link](docs/demo-artwork.png)

*The geometric image is a test illustration, not downloaded album artwork.*

| | What happens |
| --- | --- |
| **Sent** | Necessary artist and album names to [MusicBrainz](https://musicbrainz.org/); confirmed release-group IDs to [Cover Art Archive](https://musicbrainz.org/doc/Cover_Art_Archive) and its Internet Archive delivery service. Your IP address is visible to the services. |
| **Not sent** | Original ZIPs, profile names, Spotify IDs or credentials, playback dates or counts, complete history, manually chosen images or audio. |
| **Limits** | No bulk sweep of your library. At most eight unique albums per displayed page, processed in order; MusicBrainz queries stay at or below one per second. |
| **Source and limits of identification** | The **Source** link opens the corresponding MusicBrainz release group. A representative cover may differ from the country, edition or reissue you listened to. Ambiguous matches, not-found results and failures keep the default icon. |
| **Opt out** | The automatic cache is in memory only, valid for 30 minutes, and cleared when the app exits. **Turn off** stops automatic retrieval and clears that profile's automatic cache; manual artwork stays. Requests already sent cannot be recalled. |

Artwork belongs to its respective rights holders. Being able to display an image does not grant permission to redistribute it.

### If online retrieval pauses

| Status | Meaning |
| --- | --- |
| **Attempted retrieval errors** | An actual request was attempted and failed. |
| **Not checked** | The subsequent requests were stopped; this does not mean no cover exists. |
| **Not found / Unverified matches** | The lookup completed but the cover was unavailable or the match was uncertain. |

Access restrictions (HTTP 429/503), timeouts and connection failures pause the provider. Changing pages or profiles, or restarting Next with the same storage location, does not clear the pause. Once the waiting period ends, press **Retry** manually; the app does not automatically resend. Cached artwork within its lifetime, manual images and history analysis remain available. **Show 40 records** displays more rows without new image lookups.

**Verified scope:** a public sample lookup returned HTTP 503 with `X-RateLimit-Zone: global`, confirming a service-wide temporary restriction. An older version could count albums not yet checked as failures. The v0.2.1 synthetic test reproduced the condition, distinguished one attempted error from seven unqueried albums, and verified pause and manual retry. Successful real cover-art retrieval from the live service remains unverified. Next cannot remove a provider's restriction.

<details>
<summary>Use, replace or remove a manually selected image</summary>

Select the track or album thumbnail, open **Artwork details → Advanced settings · Manage manual artwork → Choose artwork**. A **Track only** image overrides one **Shared by matching artist and album**. To distinguish same-named editions, use Track only; where an album ID exists, Album-specific is available. Artwork cannot be assigned without sufficient identifying information.

PNG, JPEG and WebP still images are supported: up to 8 MiB, up to 6,000 px per side and up to 12 megapixels. Next stores a proportionally resized PNG up to 360 px on its longest side within that profile's database, without storing the original file, filename, path or EXIF metadata. Manual artwork is not sent to external services.

**Remove artwork** removes the application's association without changing the original file. It does not guarantee secure erasure from database free space or existing backups.

</details>

## Privacy and storage

Listening analysis and search take place on your device, separately from optional artwork lookup. The public repository, distribution archives and this page contain no user Spotify ZIP, profile database, personal ranking, personal image or external-service cover art. There is no telemetry or app-managed auto-update. Official Spotify pages open in your default browser only when you choose a button for a valid track, artist or album ID. No in-app playback.

<details>
<summary>Storage locations, backups, removal and portable launch</summary>

| OS | Default data directory |
| --- | --- |
| Windows | `%LOCALAPPDATA%\local.listeningatlas.next` |
| macOS | `~/Library/Application Support/local.listeningatlas.next` |
| Linux | `${XDG_DATA_HOME:-~/.local/share}/local.listeningatlas.next` |

Each profile has a separate SQLite database. These are not encrypted vaults; use separate OS accounts on a shared computer. To back up your data, exit the app and copy the entire data folder, not just the live database.

Run an executable in a writable location with `--portable` to store profile data beside it in `ListeningAtlasNext.Data/`. WebView caches and display preferences may remain in OS storage. To remove all profiles, quit Next and delete only the appropriate Next-specific data directory. The original export ZIPs are unaffected.

</details>

## Development and verification

<details>
<summary>Build from source</summary>

The UI uses **Svelte 5, TypeScript and Vite**; charts use **Apache ECharts**; the desktop runtime uses **Tauri 2 and Rust**, backed by **SQLite**. Rust handles file selection and aggregation.

### Repository layout

| Location | What's inside |
| --- | --- |
| `src/` | Product interface, charts, and language dictionaries |
| `src-tauri/` | Native application, local storage and analysis; all app icons and [the original SVG](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/blob/main/src-tauri/icons/app-icon.svg) live in `src-tauri/icons/` |
| `docs/` | Documentation and anonymous screenshots; translated READMEs are in `docs/readme/` |
| `scripts/`, `tests/`, `.github/workflows/` | Build and packaging tools, synthetic regression tests, and CI |

The repository root retains the English README, .gitignore, dependency manifests and lockfiles, HTML entry point, Rust toolchain, and Vite/Svelte/TypeScript configuration so the standard toolchain discovers them normally.

### Local build and test

Install the [Tauri prerequisites for your OS](https://v2.tauri.app/start/prerequisites/), the [pinned Rust toolchain](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/blob/main/rust-toolchain.toml), Node.js 24 and pnpm 11.25.0. Run from the repository root:

```sh
pnpm install --frozen-lockfile
pnpm run check
pnpm run build
cargo test --manifest-path src-tauri/Cargo.toml --locked
pnpm exec tauri dev
```

To build release candidates on the corresponding OS:

- Windows: `node scripts/native-build.mjs portable`
- macOS: `node scripts/native-build.mjs app`
- Linux: `node scripts/native-build.mjs deb`

See the [CI workflow](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/blob/main/.github/workflows/native-preview.yml) and [verification runs](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/actions/workflows/native-preview.yml) for the three-platform builds and anonymous synthetic tests. [Preview 7's CI run](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/actions/runs/51683511862) passed on all three platforms. Verification recorded 133 passing Rust tests (2 ignored), 700 UI conditions and 400 independently checked conditions, and a comparison of 70,508 previous values across 26 native IPC responses. Tests used synthetic records, not personal listening histories. Passing CI does not guarantee physical GUI operation, developer signatures or notarization.

Preview 8 local verification: 168 passing Rust tests (4 explicitly ignored); the separate 120,000-row update test also passed. Across five languages and five widths, 950 UI conditions passed, plus 300 independent compiled-UI conditions and 131 additional operations. Studio passed 25 layout/language conditions and 90 PNG cases. The final Windows native build matched 83,447 previous scalar values in 26 IPC responses, and isolated synthetic native file dialogs verified ZIP preview/apply, PNG, CSV and URI-list saves and cancel. No personal records or actual external artwork requests were used in public tests or screenshots. See the Preview 8 release notes for the exact CI and package verification results.

Preview 9 local verification: 177 passing Rust tests (5 explicitly ignored), the separate 120,000-row anonymous history-update test, and the exact native Windows comparison of 178,626 prior scalar values in 32 IPC responses all passed. The synthetic leap-day drill, hourly/minute time windows, track and single-play details, original zoom and selection restoration, five UI languages, restart and offline behavior were verified. Studio's initial recorded-name display, date hiding, optional anonymization and matching PNG preview/save were verified through 25 layout/language conditions, 90 named PNG cases and 5 anonymized PNG cases. See the Preview 9 release notes for the final independent UI, CI and distribution-package results. The previous 950 UI conditions and 150 new day-detail conditions passed; after the final layout change, all 150 new conditions and 20 focused timeline/zoom regressions passed again, with no browser request or page errors.

Preview 10 local verification: 191 passing Rust tests (6 explicitly ignored), the separate 120,000-row anonymous history-update test, and 34 unchanged native Windows IPC queries with 220,274 scalar comparisons against Preview 9 all passed. The intentionally updated playlist response, names, same-name identities, empty/missing lists, search, five languages, restart and offline behavior were verified. The 1,100 existing UI conditions and 150 new anonymous conditions passed; see the release notes for the final independent UI/CI/package scope. Actual final native file-picker selection and cancellation for this repair were not verified; the synthetic UI mocks and transactional native Rust repair tests passed.

</details>

<details>
<summary>Project independence, notices, known limits and issue reports</summary>

- Next is a separate project from the original Listening Atlas. Its code and assets were developed independently, informed by lessons about the original interface and usability. You do not need to overwrite or migrate the original app. Next is not an official Spotify app.
- Each distribution includes `THIRD_PARTY_NOTICES.txt` for the libraries used. These notices do not establish reuse terms for Next itself.
- Yearly review, Discover and Technical data can only display what the export provides. Missing data is distinct from zero and a negative evaluation.
- To [report an issue](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/issues), include your OS, Next version and reproduction steps. **Do not attach personal ZIPs, databases, raw logs or screenshots showing your history or names.**

</details>

[Release notes and downloads](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify/releases) · [Read this guide with images on GitHub](https://github.com/Taichi2005/Listening-Atlas-Next-for-Spotify#readme)
