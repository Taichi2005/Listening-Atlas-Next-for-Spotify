import type {Summary,Column} from './model';
import {number,validDate} from './model';
export type Grain='auto'|'month'|'week'|'day';
export type ResolvedGrain=Exclude<Grain,'auto'>;
export type DayRange={from:string;to:string};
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
export const grainLabel=(grain:ResolvedGrain)=>({month:'月別',week:'週別',day:'日別'})[grain]??'時系列';
export function rangeText(range:DayRange|null|undefined){return range?`${range.from} ～ ${range.to}`:'—';}
export function bucketLabel(row:Bucket):string {
  const status=row.status==='partial'?'一部時間不明':row.status==='unknown'?'時間不明':row.status==='outside'?'観測範囲外':row.status==='empty'?'記録なし':row.ms===0&&row.events>0?'0msの記録あり':'記録あり';
  return status+(row.partialCoverage?'（観測範囲の一部）':'');
}
export function preciseDuration(ms:number|null):string{
  if(ms===null||!Number.isFinite(ms)||ms<0)return '—';
  if(ms===0)return '0秒';
  if(ms<1000)return '1秒未満';
  const seconds=Math.floor(ms/1000),h=Math.floor(seconds/3600),m=Math.floor(seconds/60)%60,s=seconds%60;
  return h?`${number(h)}時間 ${m}分 ${s}秒`:m?`${m}分 ${s}秒`:`${s}秒`;
}
export function bucketLines(row:Bucket):string{
  return [rangeText(row),`再生時間: ${row.ms===null?(row.status==='empty'?'記録なし':row.status==='outside'?'観測範囲外':'時間不明'):preciseDuration(row.ms)+'（'+number(row.ms)+' ms）'}`,`再生回数: ${number(row.plays)} 回 / 履歴: ${number(row.events)} 件`,`時間不明 ${number(row.missing)} 件 / 0ms ${number(row.zero)} 件`,bucketLabel(row)].join('\n');
}
