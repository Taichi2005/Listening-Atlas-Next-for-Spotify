import {t,currentLocale} from "./i18n";
import type {Summary,Column} from './model';
import {number,validDate} from './model';
export type Grain='auto'|'month'|'week'|'day';
export type ResolvedGrain=Exclude<Grain,'auto'>;
export type DayRange={from:string;to:string}; export type TimelineSelection={range:DayRange;grain:Grain;month?:string}; export type TimelineBookmark={selection:TimelineSelection;trail:TimelineSelection[]};
export type BucketStatus='known'|'partial'|'unknown'|'empty'|'outside';
export interface Bucket extends DayRange {
  key:string; ms:number|null; plays:number; events:number; zero:number; missing:number;
  status:BucketStatus;partialCoverage?:boolean;
}
export interface TimelineResult {
  topTrack?:import('./model').Row|null;topArtist?:import('./model').Row|null;coverageSources?:{source:string;firstAt:string|null;lastAt:string|null;events:number;selectedEvents:number}[]; view:'timeline';domain:DayRange|null;range:DayRange|null;coverage:DayRange|null;grain:ResolvedGrain;
  rail:Bucket[];rows:Bucket[];summary:Summary[];columns:Column[];note:string;
}
export const DAY=86_400_000;
export const dayEpoch=(day:string)=>day&&validDate(day)?Date.parse(day+'T00:00:00Z'):NaN;
export const epochDay=(ms:number)=>new Date(ms).toISOString().slice(0,10);
export const validRange=(range:DayRange|null|undefined):range is DayRange=>Boolean(range&&Number.isFinite(dayEpoch(range.from))&&Number.isFinite(dayEpoch(range.to))&&range.from<=range.to);
export const equalRange=(a:DayRange|null|undefined,b:DayRange|null|undefined)=>a?.from===b?.from&&a?.to===b?.to;
export const daysIn=(r:DayRange)=>(dayEpoch(r.to)-dayEpoch(r.from))/DAY+1;
export function clampRange(r:DayRange,domain:DayRange):DayRange|null {
  if(!validRange(r)||!validRange(domain))return null;
  const from=r.from<domain.from?domain.from:r.from;
  const to=r.to>domain.to?domain.to:r.to;
  return from<=to?{from,to}:null;
}
export function percentages(domain:DayRange,r:DayRange):[number,number]{
  const d=dayEpoch(domain.from),span=daysIn(domain)*DAY;
  return [Math.max(0,(dayEpoch(r.from)-d)/span*100),Math.min(100,(dayEpoch(r.to)+DAY-d)/span*100)];
}
export function fromPercentages(domain:DayRange,start:number,end:number):DayRange{
  const days=daysIn(domain),origin=dayEpoch(domain.from);
  const lo=Math.min(days-1,Math.max(0,Math.round(start/100*days)));
  const hi=Math.min(days,Math.max(lo+1,Math.round(end/100*days)))-1;
  return {from:epochDay(origin+lo*DAY),to:epochDay(origin+hi*DAY)};
}
export const grainLabel=(grain:ResolvedGrain)=>({month:t("ui.app.145"),week:t("ui.app.144"),day:t("ui.app.143")})[grain]??t("ui.timeline.001");
export function rangeText(range:DayRange|null|undefined){return range?currentLocale().date(range.from)+" ～ "+currentLocale().date(range.to):"—";}
export function bucketLabel(row:Bucket):string {
  const status=row.status==='partial'?t("ui.timeline.002"):row.status==='unknown'?t("ui.detail-dialog.034"):row.status==='outside'?t("ui.timeline.003"):row.status==='empty'?t("ui.app.116"):row.ms===0&&row.events>0?t("ui.timeline.004"):t("ui.timeline.005");
  return status+(row.partialCoverage?t("ui.timeline.006"):'');
}
export function preciseDuration(ms:number|null):string{
  if(ms===null||!Number.isFinite(ms)||ms<0)return '—';
  if(ms===0)return t("ui.model.004");
  if(ms<1000)return t("ui.model.003");
  const seconds=Math.floor(ms/1000),h=Math.floor(seconds/3600),m=Math.floor(seconds/60)%60,s=seconds%60;
  return h?t("ui.timeline.007", {p0:(number(h)),p1:(m),p2:(s)}):m?t("ui.model.002", {p0:(m),p1:(s)}):t("ui.artwork.027", {p0:(s)});
}
export function bucketLines(row:Bucket):string{
  return [rangeText(row),t("ui.timeline.008", {p0:(row.ms===null?(row.status==='empty'?t("ui.app.116"):row.status==='outside'?t("ui.timeline.003"):t("ui.detail-dialog.034")):preciseDuration(row.ms)+'（'+number(row.ms)+' ms）')}),t("ui.timeline.009", {p0:(number(row.plays)),p1:(number(row.events))}),t("ui.timeline.010", {p0:(number(row.missing)),p1:(number(row.zero))}),bucketLabel(row)].join('\n');
}
