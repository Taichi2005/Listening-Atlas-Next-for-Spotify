import type {Locale} from '../i18n';
import {studioIntl,studioText,type StudioKey} from './strings';

export type DateRange={from:string;to:string};
export type Preset='current'|'last7'|'last30'|'last90'|'year'|'month'|'custom'|'all';
export type CardKind='receipt'|'fan'|'wall';
export type CardMetric='time'|'plays'|'plays30';
export type CardGroup='track'|'artist'|'album';
export type CardRatio='square'|'story'|'wide';
export type CardTheme='light'|'dark';
export const dimensions:Record<CardRatio,readonly [number,number]>={square:[1080,1080],story:[1080,1920],wide:[1600,900]};
export const periods:Preset[]=['current','last7','last30','last90','year','month','custom','all'];
export const kinds:CardKind[]=['receipt','fan','wall'];
export const metrics:CardMetric[]=['time','plays','plays30'];
export const groups:CardGroup[]=['track','artist','album'];
export const ratios:CardRatio[]=['square','story','wide'];
export const mediaLabels:Record<string,StudioKey>={'':'allMedia',music:'music',podcast:'podcast',audiobook:'audiobook',video:'video',unknown:'unknownMedia'};
export const oneGroup:Record<CardGroup,StudioKey>={track:'trackOne',artist:'artistOne',album:'albumOne'};
export interface StudioStats {
 events:number|null;plays:number|null;plays30:number|null;ms:number|null;days:number|null;zero:number|null;missing:number|null;
 uniqueTracks:number|null;uniqueArtists:number|null;uniqueAlbums:number|null;calendarDays:number|null;coveredDays:number|null;source:'extended'|'account'|null;
}
export interface StudioSummary {range:DateRange|null;coverage:DateRange|null;stats:StudioStats}
export interface StudioRank {rank:number;name:string;byline:string;value:number}
export interface StudioData extends StudioSummary {rows:StudioRank[]}
export interface StudioSettings {kind:CardKind;metric:CardMetric;group:CardGroup;ratio:CardRatio;theme:CardTheme;language:Locale;top:number;showNames:boolean;showDates:boolean;media:string}
export interface CardLine {rank:number;name:string;detail:string;value:string;raw:number}
export interface CardModel {
 kind:CardKind;ratio:CardRatio;theme:CardTheme;language:Locale;title:string;period:string;media:string;metric:string;group:string;
 source:string;total:string;tiles:{label:string;value:string}[];rankHeading:string;rows:CardLine[];
 missing:string;coverageNote:string;foot:string;empty:boolean;noRanks:string;totalLabel:string;rankOne:string;zeroLabel:string;zeroValue:string;
}
export const validDay=(value:string)=>/^\d{4}-\d{2}-\d{2}$/.test(value)&&value>='0001-01-01'&&Number.isFinite(Date.parse(value))&&new Date(value+'T00:00:00Z').toISOString().slice(0,10)===value;
export const validRange=(range:DateRange)=> (!range.from||validDay(range.from))&&(!range.to||validDay(range.to))&&(!range.from||!range.to||range.from<=range.to);
const dateRange=(x:unknown):DateRange|null=>{
 if(!x||typeof x!=='object')return null;
 const v=x as Record<string,unknown>;
 return typeof v.from==='string'&&typeof v.to==='string'&&validDay(v.from)&&validDay(v.to)&&v.from<=v.to?{from:v.from,to:v.to}:null;
};
function dayOffset(day:string,delta:number){const d=new Date(day+'T00:00:00Z');d.setUTCDate(d.getUTCDate()+delta);const out=d.toISOString().slice(0,10);return validDay(out)?out:'0001-01-01';}
export function resolvePeriod(preset:Preset,current:DateRange,coverage:DateRange|null,year:string,month:string,custom:DateRange):DateRange|null{
 if(preset==='all')return {from:'',to:''};
 if(preset==='current')return validRange(current)?current:null;
 if(preset==='custom')return custom.from&&custom.to&&validRange(custom)?custom:null;
 if(preset==='year'){const range={from:year+'-01-01',to:year+'-12-31'};return validRange(range)&&Boolean(range.from)?range:null;}
 if(preset==='month'){const from=month+'-01';if(!validDay(from))return null;
   const end=new Date(from+'T00:00:00Z');end.setUTCMonth(end.getUTCMonth()+1);end.setUTCDate(0);
   const range={from,to:end.toISOString().slice(0,10)};return validRange(range)?range:null;
 }
 if(!coverage)return null;
 return {from:dayOffset(coverage.to,-(preset==='last7'?6:preset==='last30'?29:89)),to:coverage.to};
}
const integer=(x:unknown):number|null=>typeof x==='number'&&Number.isSafeInteger(x)&&x>=0?x:null;
const fields=['events','plays','plays30','ms','days','zero','missing','uniqueTracks','uniqueArtists','uniqueAlbums'] as const;
const obj=(x:unknown)=>x&&typeof x==='object'&&!Array.isArray(x)?x as Record<string,unknown>:null;
export function parseSummary(raw:unknown):StudioSummary {
 const r=obj(raw),s=obj(r?.stats);if(!r||!s||!fields.every(k=>k in s))throw new Error('Studio summary');
 const nums=Object.fromEntries(fields.map(k=>[k,integer(s[k])])) as Omit<StudioStats,'source'|'calendarDays'|'coveredDays'>;
 const source=s.source==='extended'||s.source==='account'?s.source:null;
 return {range:dateRange(r.range),coverage:dateRange(r.coverage),stats:{...nums,source,calendarDays:integer(s.calendarDays),coveredDays:integer(s.coveredDays)}};
}
/** Strip controls and bidi override marks; Canvas only draws literal glyphs, never HTML. */
export function displayName(value:unknown):string{
 return typeof value==='string'?Array.from(value.replace(/[\x00-\x1F\x7F-\x9F\u061C\u200E\u200F\u202A-\u202E\u2066-\u2069]/g,' ').replace(/\s+/g,' ').trim()).slice(0,256).join(''):'';
}
export function parseRanks(raw:unknown,metric:CardMetric,group:CardGroup,top:number):StudioRank[]{
 const r=obj(raw);if(!r||!Array.isArray(r.rows))throw new Error('Studio ranking');
 const field=metric==='time'?'ms':metric;
 return r.rows.slice(0,top).flatMap((rawRow,i)=>{
  const row=obj(rawRow);if(!row)return [];
  const value=integer(row[field]);if(value===null||value===0)return [];
  return [{rank:integer(row.rank)??i+1,name:displayName(row.title),byline:group==='artist'?'':displayName(row.artist),value}];
 });
}
export function formatValue(value:number|null,metric:CardMetric,language:Locale):string {
 if(value===null||!Number.isSafeInteger(value)||value<0)return '—';
 const tr=(key:StudioKey,params:Record<string,string|number>={})=>studioText(language,key,params);
 const n=(a:number)=>new Intl.NumberFormat(studioIntl(language)).format(a);
 if(metric!=='time')return n(value);
 if(value>0&&value<1000)return tr('subSecond');
 const seconds=Math.floor(value/1000),h=Math.floor(seconds/3600),m=Math.floor(seconds/60)%60,s=seconds%60;
 return h>0?tr('durationHM',{h:n(h),m:n(m)}):m>0?tr('durationMS',{m:n(m),s:n(s)}):tr('durationS',{s:n(s)});
}
export function formatPeriod(range:DateRange|null,language:Locale):string{
 const tr=(key:StudioKey)=>studioText(language,key);
 if(!range)return tr('noCoverage');
 return (range.from||tr('openStart'))+' — '+(range.to||tr('openEnd'));
}
export function makeCard(data:StudioData,settings:StudioSettings,range:DateRange):CardModel {
 const {kind,ratio,theme,metric,group,language,media,showNames,showDates,top}=settings;
 const tr=(key:StudioKey,params:Record<string,string|number>={})=>studioText(language,key,params);
 const fmt=(value:number|null,m:CardMetric='plays')=>formatValue(value,m,language);
 const s=data.stats,empty=s.events===0;
 const selectedRange=data.range??range;
 const selectedMetric=metric==='time'?s.ms:metric==='plays'?s.plays:s.plays30;
 const unique=group==='track'?s.uniqueTracks:group==='artist'?s.uniqueArtists:s.uniqueAlbums;
 const source=tr(s.source==='extended'?'sourceExtended':s.source==='account'?'sourceAccount':'sourceUnknown');
 const rows=data.rows.slice(0,top).map(row=>({
  rank:row.rank,name:showNames?(row.name||tr('unknown')):tr('anonLabel',{group:tr(oneGroup[group]),rank:fmt(row.rank)}),
  detail:showNames?row.byline:'',raw:row.value,value:fmt(row.value,metric)
 }));
 return {
  kind,ratio,theme,language,title:tr(kind),period:showDates?formatPeriod(selectedRange,language):tr('selected'),
  media:tr(mediaLabels[media]??'unknownMedia'),metric:tr(metric),group:tr(group),source:tr('sourceLabel',{source}),
  total:fmt(selectedMetric,metric),tiles:[
  {label:tr('time'),value:fmt(s.ms,'time')},{label:tr('plays'),value:fmt(s.plays)},
  {label:tr('plays30'),value:fmt(s.plays30)},{label:tr('days'),value:fmt(s.days)},
  {label:tr(group==='track'?'uniqueTrack':group==='artist'?'uniqueArtist':'uniqueAlbum'),value:fmt(unique)},{label:tr('events'),value:fmt(s.events)}
  ],rankHeading:tr('rankHeader',{count:fmt(rows.length)})+' · '+tr(group)+' · '+tr(metric),rows,
  missing:tr('missing',{missing:fmt(s.missing),events:fmt(s.events)}),coverageNote:tr('coverageNote',{covered:fmt(s.coveredDays),days:fmt(s.calendarDays)}),foot:tr('knownOnly'),
  empty,noRanks:tr('noRanks'),totalLabel:tr('cardTotal'),rankOne:tr('number1'),zeroLabel:tr('zero'),zeroValue:fmt(s.zero)
 };
}
