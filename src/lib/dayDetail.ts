import type {Row,Column,Summary} from './model';
import type {DetailRange,DetailTarget} from './detail';
import {validTarget,workUri,exactTimeScope} from './detail';
import type {LocaleContext} from './i18n';
import {preciseDuration,type BucketStatus,type DayRange} from './timeline';

export interface DaySlot {hour:number;minute?:number;key:string;fromAt:string;toAtExclusive:string;events:number;plays:number;plays30?:number;ms:number|null;zero:number;missing:number;status:BucketStatus;statusLabel?:string;partialCoverage?:boolean}
export interface DayStats {events?:number;plays?:number;plays30?:number;ms?:number|null;zero?:number;missing?:number}
export interface DayQueryResult {
 view:'day_detail';day:string;hour?:number|null;minute?:number|null;
 selection:{fromAt:string;toAtExclusive:string};coverage?:DayRange|null;coverageTime?:{firstAt:string;lastAt:string}|null;
 stats:DayStats;dayStats:DayStats;summary:Summary[];hours:DaySlot[];minutes?:DaySlot[];
 rows:Row[];columns:Column[];total:number;offset:number;limit:number;note:string;
 tracks:Row[];trackColumns:Column[];trackTotal:number;trackOffset:number;trackLimit:number;
}
export const two=(n:number)=>String(n).padStart(2,'0');
export const slotLabel=(slot:DaySlot,minuteMode=false)=>minuteMode?two(slot.hour)+':'+two(slot.minute??0):two(slot.hour)+':00';
export const slotStatus=(c:LocaleContext,r:DaySlot)=>{
 const base=r.status==='known'&&r.ms===0&&r.events>0?c.t('ui.day.zero'):r.statusLabel??c.t(r.status==='outside'?'ui.day.outside':r.status==='empty'?'ui.day.empty':r.status==='unknown'?'ui.day.unknown':r.status==='partial'?'ui.day.partial':'ui.day.known');
 return base+(r.partialCoverage?c.t('ui.timeline.006'):'');
};
function expectedWindow(day:string,hour:number|null,minute:number|null){
 const base=Date.parse(day+'T00:00:00Z');if(!Number.isFinite(base))return;
 const lo=base+(hour??0)*3600000+(minute??0)*60000,hi=lo+(hour===null?86400000:minute===null?3600000:60000);
 const stamp=(ts:number)=>new Date(ts).toISOString().slice(0,19).replace('T',' ');
 return {fromAt:stamp(lo),toAtExclusive:stamp(hi)};
}
function matchesWindow(w:{fromAt?:string;toAtExclusive?:string}|undefined,day:string,h:number|null,m:number|null){const expected=expectedWindow(day,h,m);return Boolean(expected&&w?.fromAt===expected.fromAt&&w?.toAtExclusive===expected.toAtExclusive);}
export const shownDuration=(value:unknown)=>typeof value==='number'&&Number.isFinite(value)&&value>=0?preciseDuration(value):'?';
export const countText=(c:LocaleContext,v:unknown)=>typeof v==='number'&&Number.isFinite(v)&&v>=0?c.number(v):'?';
export function slotText(c:LocaleContext,slot:DaySlot,minuteMode=false){return [slotLabel(slot,minuteMode)+' JST',slotStatus(c,slot),shownDuration(slot.ms),c.t('ui.day.records')+' '+countText(c,slot.events)].join(' · ');}
export function scopeFor(data:DayQueryResult,media:string,scopeQ?:string):DetailRange{
 return {from:data.day,to:data.day,media,...(exactTimeScope(data.selection.fromAt,data.selection.toAtExclusive)??{}),...(scopeQ?{scopeQ}:{})};
}
/** Never infer a work from its title or attach a non-work URI. */
export function workTarget(row:Row):DetailTarget|undefined{
 const target=validTarget(row.detailKey);
 return workUri(row.uri)&&target?.view==='track_detail'&&target.opts.uri===row.uri?target:undefined;
}
export function recordTarget(row:Row):DetailTarget|undefined{
 const explicit=validTarget(row.recordKey)??validTarget(row.detailKey);
 if(explicit?.view==='play_detail')return explicit;
 if(Number.isSafeInteger(row.id)&&Number(row.id)>0)return {view:'play_detail',opts:{id:row.id}};
}
export const isTimeIndex=(v:unknown,max:number):v is number=>typeof v==='number'&&Number.isInteger(v)&&v>=0&&v<=max;
export function validDayResult(raw:unknown,day:string,hour:number|null,minute:number|null):raw is DayQueryResult{
 if(!raw||typeof raw!=='object')return false;const v=raw as DayQueryResult;
 return v.view==='day_detail'&&v.day===day&&(v.hour??null)===hour&&(v.minute??null)===minute
  &&matchesWindow(v.selection,day,hour,minute)&&Boolean(v.dayStats)&&Boolean(v.stats)
  &&Array.isArray(v.hours)&&v.hours.length===24&&v.hours.every((s,i)=>s.hour===i&&matchesWindow(s,day,i,null))
  &&(hour===null||Array.isArray(v.minutes)&&v.minutes.length===60&&v.minutes.every((s,i)=>s.hour===hour&&s.minute===i&&matchesWindow(s,day,hour,i)))
  &&Array.isArray(v.rows)&&Array.isArray(v.columns)&&Array.isArray(v.tracks)&&Array.isArray(v.trackColumns)
  &&Number.isSafeInteger(v.total)&&v.total>=v.rows.length&&Number.isSafeInteger(v.trackTotal)&&v.trackTotal>=v.tracks.length;
}
