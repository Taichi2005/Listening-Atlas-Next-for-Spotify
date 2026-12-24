export type View = 'overview' | 'rankings' | 'history' | 'library' | 'playlists' | 'wrapped' | 'technical' | 'discovery';
export type Cell = string | number | boolean | null | undefined;
export interface Row { [key: string]: unknown }
export interface Column { key: string; label: string; format?: string }
export interface Summary { label: string; value: Cell; unit?: string }
export interface Result {
  charts?: import('./technical').TechnicalChartSpec[];
  years?: number[];
  view: View; columns: Column[]; rows: Row[]; total: number;
  offset: number; limit: number; summary: Summary[]; note: string
}
export type Theme = 'system' | 'light' | 'dark';
export const number = (n: number) => new Intl.NumberFormat('ja-JP', { maximumFractionDigits: 2 }).format(n);
export function duration(value: number): string {
  if (!Number.isFinite(value) || value < 0) return '—';
  const seconds = Math.floor(value / 1000);
  const h = Math.floor(seconds / 3600), m = Math.floor(seconds / 60) % 60, s = seconds % 60;
  return h ? `${number(h)}時間 ${m}分` : m ? `${m}分 ${s}秒` : seconds ? `${s}秒` : value ? '1秒未満' : '0秒';
}
export function formatCell(value: unknown, format?: string): string {
  if (value == null || value === '') return '—';
  if (typeof value === 'number') {
    if (!Number.isFinite(value)) return '—';
    if (format === 'boolean') return value === 1 ? 'はい' : value === 0 ? 'いいえ' : '—';
    if (format === 'duration' || format === 'ms') return duration(value);
    if (format === 'percent') return `${number(value)}%`;
    return number(value);
  }
  if (typeof value === 'boolean') return value ? 'はい' : 'いいえ';
  if (typeof value === 'string') {
    if (format === 'media') return ({music:'音楽',podcast:'ポッドキャスト',audiobook:'オーディオブック',video:'動画',unknown:'不明'} as Record<string,string>)[value] ?? value;
    return value;
  }
  return '—';
}
export function summaryText(s: Summary): string {
  if (s.value == null) return '—';
  if (s.unit === 'ms' && typeof s.value === 'number') return duration(s.value);
  return formatCell(s.value) + (s.unit ? ` ${s.unit}` : '');
}
export function trackId(row: Row): string | undefined {
  for (const candidate of [row.trackId, row.spotifyTrackId, row.uri, row.trackUri, row.id]) {
    if (typeof candidate !== 'string') continue;
    const match = /^(?:spotify:track:)?([A-Za-z0-9]{22})$/.exec(candidate);
    if (match) return match[1];
  }
}
export function titleText(row: Row): string {
  return String(row.track ?? row.trackName ?? row.title ?? row.name ?? row.label ?? '曲名なし');
}
export function artistText(row: Row): string {
  return String(row.artist ?? row.artistName ?? row.creator ?? '');
}
export function validDate(d: string): boolean {
  if (!d) return true;
  return /^\d{4}-\d{2}-\d{2}$/.test(d) && Number.isFinite(Date.parse(d)) && new Date(d).toISOString().slice(0, 10) === d;
}
export function jstDate(date: Date = new Date()): string {
  return new Intl.DateTimeFormat('sv-SE', { timeZone: 'Asia/Tokyo', year: 'numeric', month: '2-digit', day: '2-digit' }).format(date);
}
export function daysBefore(days: number): string {
  const today = new Date(jstDate() + 'T00:00:00Z');
  today.setUTCDate(today.getUTCDate() - days);
  return today.toISOString().slice(0, 10);
}
export const views: {id: View; label: string; icon: string; desc: string; group: string}[] = [
  {id:'overview', label:'概要', icon:'overview', desc:'聴いた時間と日々のリズムを見渡す', group:'分析'},
  {id:'rankings', label:'ランキング', icon:'rank', desc:'期間と集計方法を切り替えて、よく聴く音楽を知る', group:'分析'},
  {id:'history', label:'再生履歴', icon:'history', desc:'記録された再生を日付・曲名で探す', group:'分析'},
  {id:'library', label:'ライブラリ', icon:'library', desc:'エクスポートに含まれる保存曲を確認する', group:'コレクション'},
  {id:'playlists', label:'プレイリスト', icon:'list', desc:'記録されたリストとその収録曲を見る', group:'コレクション'},
  {id:'wrapped', label:'年ごとの振り返り', icon:'wrapped', desc:'取込済みSpotify公式サマリーで年ごとの傾向を見る', group:'コレクション'},
  {id:'discovery', label:'発掘', icon:'discover', desc:'記録との違いや再発掘につながる候補を探す', group:'掘り下げ'},
  {id:'technical', label:'技術データ', icon:'technical', desc:'観測できた再生環境・接続・技術情報を確認', group:'掘り下げ'}
];


