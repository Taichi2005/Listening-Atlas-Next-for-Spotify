import {t,currentLocale} from "./i18n";
import {number} from './model';
export interface TechnicalPoint {labelKey?:string;labelParams?:Record<string,unknown>;label:string;value:number|null;observed:number;eligible:number;missing:number;min?:number|null;max?:number|null;source?:string;count?:number|null}
export interface TechnicalSeries {key:string;label:string;points:TechnicalPoint[]}
export interface TechnicalChartSpec {id:string;title:string;kind:'line'|'bar'|'stacked100';unit:string;note:string;series:TechnicalSeries[];range?:{from:string;to:string;totalPeriods:number;shownPeriods:number};truncated:boolean;observedRange?:{observedFrom:string|null;observedTo:string|null};summary?:{eligible:number;observed:number;missing:number;top?:{key:string;label:string;count:number;value:number}[]};comparison?:{eligible:number;paired:number;equal:number;lower:number;higher:number;missing:number}}
export function technicalValue(value:number|null|undefined,unit:string):string {
  return typeof value==='number'&&Number.isFinite(value)?number(value)+(unit?' '+unit:''):'—';
}
export function pointText(series:string,p:TechnicalPoint,unit:string):string {
  return [series,currentLocale().date(p.label),t("ui.technical.001")+technicalValue(p.value,unit),
    ...(p.count!=null?[t("ui.technical.002")+number(p.count)+t("ui.technical.003")]:[]),
    t("ui.technical.004", {p0:(number(p.observed)),p1:(number(p.eligible)),p2:(number(p.missing))}),
    ...(p.source?[t("ui.technical.005")+p.source]:[]),
    ...(p.min!=null||p.max!=null?[t("ui.technical.006")+technicalValue(p.min,unit)+' ～ '+technicalValue(p.max,unit)]:[])].join('\n');
}

