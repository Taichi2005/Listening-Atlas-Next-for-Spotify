import type {Row,Column,Summary} from './model';
import {number,duration} from './model';
import type {DetailOpen} from './detail';
import type {LocaleContext} from './i18n';
export type Period={from:string,to:string,media?:string};
export type PeriodOpen=(range:Period)=>void;
export interface InsightProps {profileId:string;from:string;to:string;media:string;dark:boolean;refreshId:number;onDetail?:DetailOpen;onPeriod?:PeriodOpen;onError?:(message:string)=>void}
export interface PageResult {view:string;summary?:Summary[];columns?:Column[];rows?:Row[];note?:string;total?:number;offset?:number;limit?:number;coverage?:{from:string|null;to:string|null};range?:{from:string|null;to:string|null}}
export interface Measure extends Row {events?:number;plays?:number;plays30?:number;ms?:number|null;zero?:number;missing?:number;status?:string;statusLabel?:string}
export interface HeatCell extends Measure {weekday:number;hour:number;eligibleSlots?:number;skippedKnown?:number;skippedTrue?:number;shuffleKnown?:number;shuffleTrue?:number;offlineKnown?:number;offlineTrue?:number}
export interface CalendarDay extends Measure {day:string}
export interface HabitResult extends PageResult {heatmap?:HeatCell[];calendar?:CalendarDay[];calendarOffset?:number;calendarLimit?:number;calendarTotal?:number;streak?:{longestDays:number;longestFrom?:string|null;longestTo?:string|null;currentDays:number;anchorDate?:string|null;lastPositiveDate?:string|null;lastStreakDays?:number};sessions?:{count:number;gapMinutes:number;events:number;ms:number|null;meanRecordedMs?:number|null;longestRecordedMs?:number|null};breakdown?:Record<string,Row[]>}
export interface PeriodStats extends Measure {days?:number;uniqueTracks?:number;uniqueArtists?:number;uniqueAlbums?:number;msPerCalendarDay?:number|null;msPerCoveredDay?:number|null;msPerActiveDay?:number|null}
export interface ComparedPeriod extends Period {coverageStatus?:string;coverageStatusLabel?:string;coverageLabel?:string;coveredDays?:number;calendarDays?:number;stats:PeriodStats}
export interface TrendBucket extends Measure {key:string;from:string;to:string}
export interface TimeResult extends PageResult {periodA?:ComparedPeriod;periodB?:ComparedPeriod;anchorDate?:string;alignmentAdjusted?:boolean;overlapDays?:number;changes?:Record<string,number>;trendA?:TrendBucket[];trendB?:TrendBucket[];grain?:string;group?:string;metric?:string}
export interface RetentionResult extends PageResult {knownPositive?:number;allPositive?:number;groups?:Row[]}
export type BucketName='familiar'|'new'|'rediscovery';
export interface MixOptions {count:number;familiarPct:number;newPct:number;rediscoveryPct:number;artistCap:number;recentDays:number;seed:string;asOf?:string}
export type MixCounts=Record<BucketName,number>;
export interface MixResult extends PageResult {mix?:{seed?:string;reference?:string;requested:MixCounts;actual:MixCounts;shortfall:MixCounts;pool?:MixCounts;excluded?:Record<string,number>;historical?:boolean}}
export const measured=(v:unknown):v is number=>typeof v==='number'&&Number.isFinite(v)&&v>=0;
export const shownCount=(v:unknown)=>measured(v)?number(v):'—';
export const shownDuration=(v:unknown)=>measured(v)?duration(v):'—';
export const dateText=(ctx:LocaleContext,v:unknown)=>typeof v==='string'&&v?ctx.date(v):'—';
export function periodText(ctx:LocaleContext,r?:{from?:string|null;to?:string|null}|null){return r?.from&&r.to?ctx.t('ui.next.common.fromTo',{from:ctx.date(r.from),to:ctx.date(r.to)}):ctx.t('ui.next.common.noCoverage');}
export const dateOnly=(v:unknown)=>typeof v==='string'&&/^\d{4}-\d{2}-\d{2}/.test(v)?v.slice(0,10):'';
export const statusKey=(status:unknown)=>status==='outside'?'ui.next.common.outside':status==='empty'?'ui.next.common.emptyDay':status==='unknown'?'ui.next.common.missing':status==='partial'?'ui.next.common.partial':'ui.next.common.known';
export const canonicalTrack=(v:unknown):v is string=>typeof v==='string'&&/^spotify:track:[A-Za-z0-9]{22}$/.test(v);
export function safePage(d:PageResult|null|undefined,limit=40){return {offset:Math.max(0,d?.offset??0),limit:Math.max(1,d?.limit??limit),total:Math.max(0,d?.total??0)};}
