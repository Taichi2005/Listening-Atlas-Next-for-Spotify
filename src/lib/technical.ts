import {number} from './model';
export interface TechnicalPoint {label:string;value:number|null;observed:number;eligible:number;missing:number;min?:number|null;max?:number|null;source?:string;count?:number|null}
export interface TechnicalSeries {key:string;label:string;points:TechnicalPoint[]}
export interface TechnicalChartSpec {id:string;title:string;kind:'line'|'bar'|'stacked100';unit:string;note:string;series:TechnicalSeries[];range?:{from:string;to:string;totalPeriods:number;shownPeriods:number};truncated:boolean;observedRange?:{observedFrom:string|null;observedTo:string|null};summary?:{eligible:number;observed:number;missing:number;top?:{key:string;label:string;count:number;value:number}[]};comparison?:{eligible:number;paired:number;equal:number;lower:number;higher:number;missing:number}}
export function technicalValue(value:number|null|undefined,unit:string):string {
  return typeof value==='number'&&Number.isFinite(value)?number(value)+(unit?' '+unit:''):'—';
}
export function pointText(series:string,p:TechnicalPoint,unit:string):string {
  return [series,p.label,'値: '+technicalValue(p.value,unit),
    ...(p.count!=null?['内訳 '+number(p.count)+' 件']:[]),
    `観測 ${number(p.observed)} / 対象 ${number(p.eligible)} 件（欠測 ${number(p.missing)}）`,
    ...(p.source?['根拠: '+p.source]:[]),
    ...(p.min!=null||p.max!=null?['範囲: '+technicalValue(p.min,unit)+' ～ '+technicalValue(p.max,unit)]:[])].join('\n');
}

