import {t,currentLocale} from "./i18n";
export type View = 'overview' | 'rankings' | 'history' | 'library' | 'playlists' | 'wrapped' | 'technical' | 'discovery' | 'habits' | 'time_machine' | 'retention' | 'mix' | 'studio';
export type Cell = string | number | boolean | null | undefined;
export interface Row { [key: string]: unknown }
export interface Column { key: string; label: string; format?: string }
export interface Summary { label: string; value: Cell; unit?: string }
export interface Result {
  charts?: import('./technical').TechnicalChartSpec[];
  years?: number[]; playlist?:import("./playlist").PlaylistMeta|null; restoreAvailable?:boolean; missingNameCount?:number; metadataStatus?:"legacy"|"complete"|"missing"|"none";
  view: View; columns: Column[]; rows: Row[]; total: number;
  offset: number; limit: number; summary: Summary[]; note: string
}
export type Theme = 'system' | 'light' | 'dark';
export const number = (n: number) => currentLocale().number(n);
export function duration(value: number): string {
  if (!Number.isFinite(value) || value < 0) return '—';
  const seconds = Math.floor(value / 1000);
  const h = Math.floor(seconds / 3600), m = Math.floor(seconds / 60) % 60, s = seconds % 60;
  return h ? t("ui.model.001", {p0:(number(h)),p1:(m)}) : m ? t("ui.model.002", {p0:(m),p1:(s)}) : seconds ? t("ui.artwork.027", {p0:(s)}) : value ? t("ui.model.003") : t("ui.model.004");
}
export function formatCell(value: unknown, format?: string, key?:string): string {
  if (value == null || value === '') return '—';
  if (typeof value === 'number') {
    if (!Number.isFinite(value)) return '—';
    if (key==='year'||key==='selectedYear'||format==='year') return String(Math.trunc(value));
    if (format === 'boolean') return value === 1 ? t("ui.model.005") : value === 0 ? t("ui.model.006") : '—';
    if (format === 'duration' || format === 'ms') return duration(value);
    if (format === 'percent') return `${number(value)}%`;
    return number(value);
  }
  if (typeof value === 'boolean') return value ? t("ui.model.005") : t("ui.model.006");
  if (typeof value === 'string') {
    if(format==='date'||format==='datetime'||(key&&['at','ts','date','month','period','from','to','addedDate','firstAt','lastAt','firstPlayAt','lastPlayAt'].includes(key)))return currentLocale().date(value);
    if (format === 'media') return ({music:t("ui.app.121"),podcast:t("ui.app.122"),audiobook:t("ui.app.123"),video:t("ui.app.124"),unknown:t("ui.app.125")} as Record<string,string>)[value] ?? value;
    return value;
  }
  return '—';
}
export function summaryText(s: Summary): string {
  if (s.value == null) return '—';
  if (s.unit === 'ms' && typeof s.value === 'number') return s.value<0 ? '−'+duration(Math.abs(s.value)) : duration(s.value);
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
  return String(row.track ?? row.trackName ?? row.title ?? row.name ?? row.label ?? t("ui.app.030"));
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
  {id:'overview', label:"ui.model.007", icon:'overview', desc:"ui.model.008", group:"ui.model.009"},
  {id:'rankings', label:"ui.model.010", icon:'rank', desc:"ui.model.011", group:"ui.model.009"},
  {id:'history', label:"ui.model.012", icon:'history', desc:"ui.model.013", group:"ui.model.009"},
  {id:'library', label:"ui.model.014", icon:'library', desc:"ui.model.015", group:"ui.model.016"},
  {id:'playlists', label:"ui.app.139", icon:'list', desc:"ui.model.017", group:"ui.model.016"},
  {id:'wrapped', label:"ui.model.018", icon:'wrapped', desc:"ui.model.019", group:"ui.model.016"},
  {id:'discovery', label:"ui.model.020", icon:'discover', desc:"ui.model.021", group:"ui.model.022"},
  {id:'technical', label:"ui.import-result-summary.009", icon:'technical', desc:"ui.model.023", group:"ui.model.022"},
  {id:'habits',label:'ui.next.nav.habits',icon:'rhythm',desc:'ui.next.nav.habits.desc',group:'ui.model.009'},
  {id:'time_machine',label:'ui.next.nav.time',icon:'compare',desc:'ui.next.nav.time.desc',group:'ui.model.009'},
  {id:'retention',label:'ui.next.nav.retention',icon:'return',desc:'ui.next.nav.retention.desc',group:'ui.model.022'},
  {id:'mix',label:'ui.next.nav.mix',icon:'mix',desc:'ui.next.nav.mix.desc',group:'ui.next.nav.create'},
  {id:'studio',label:'ui.next.nav.studio',icon:'studio',desc:'ui.next.nav.studio.desc',group:'ui.next.nav.create'}
];



export const getViews=(ctx=currentLocale())=>views.map(v=>({...v,label:ctx.text(v.label),desc:ctx.text(v.desc),group:ctx.text(v.group)}));
