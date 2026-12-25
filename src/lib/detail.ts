import {t,currentLocale} from "./i18n";
import {validDate,type Row,type Column,type Summary} from './model';
export type DetailView='track_detail'|'artist_detail'|'album_detail'|'play_detail';
export type DetailTarget={view:DetailView;opts:Record<string,unknown>};
export const entityUri=(value:unknown):value is string=>typeof value==='string'&&/^spotify:(?:track|artist|album):[A-Za-z0-9]{22}$/.test(value);
export type DetailRange={from:string;to:string;media?:string;fromAt?:string;toAtExclusive?:string;scopeQ?:string}; export const workUri=(value:unknown):value is string=>typeof value==="string"&&/^spotify:(?:track|episode|chapter|audiobook):[A-Za-z0-9]{22}$/.test(value);
export function isJstStamp(value:unknown):value is string{
  if(typeof value!=='string'||!/^\d{4}-\d{2}-\d{2} (?:[01]\d|2[0-3]):[0-5]\d:[0-5]\d$/.test(value))return false;
  return validDate(value.slice(0,10));
}
export function exactTimeScope(fromAt:unknown,toAtExclusive:unknown):{fromAt:string;toAtExclusive:string}|undefined{
  return isJstStamp(fromAt)&&isJstStamp(toAtExclusive)&&fromAt<toAtExclusive?{fromAt,toAtExclusive}:undefined;
}
export function validTarget(value:unknown):DetailTarget|undefined {
  if(!value||typeof value!=='object')return;
  const v=value as Record<string,unknown>;
  if(!['track_detail','artist_detail','album_detail','play_detail'].includes(String(v.view))||!v.opts||typeof v.opts!=='object'||Array.isArray(v.opts))return;
  const source=v.opts as Record<string,unknown>,opts:Record<string,unknown>={};
  for(const k of ['uri','media','title','artist','album'])if(source[k]===null||typeof source[k]==='string')opts[k]=source[k];
  for(const k of ['eventId','id'])if(Number.isSafeInteger(source[k])&&Number(source[k])>0)opts[k]=source[k];
  if(v.view==='play_detail'&&!opts.id)return;
  if(v.view!=='play_detail'){
    for(const k of ['from','to'])if(typeof source[k]==='string'&&String(source[k]).length>0&&validDate(String(source[k])))opts[k]=source[k];
    Object.assign(opts,exactTimeScope(source.fromAt,source.toAtExclusive)??{});if(typeof source.scopeQ==="string"&&source.scopeQ.trim())opts.scopeQ=source.scopeQ;
  }
  return {view:v.view as DetailView,opts};
}
export function targetFor(row:Row):DetailTarget|undefined {
  const provided=validTarget(row.detailKey);
  if(provided)return provided;
  if(typeof row.id==='number'&&Number.isSafeInteger(row.id)&&row.id>0)return {view:'track_detail',opts:{eventId:row.id}};
  if(entityUri(row.uri)&&row.uri.startsWith('spotify:track:'))return {view:'track_detail',opts:{uri:row.uri}};
}
export type DetailOpen=(target:DetailTarget,row:Row,trigger:HTMLElement,range?:DetailRange)=>void;
export interface DetailSubject {title?:string|null;artist?:string|null;album?:string|null;uri?:string|null;media?:string|null;identity?:'uri'|'fields'|'event'|'artist'|'album';evidence?:string;metadataSource?:string|null;links?:Record<string,DetailTarget>}
export interface DetailStats {source?:string|null;sourceLabel?:string|null;events?:number;plays?:number;plays30?:number;ms?:number|null;days?:number;revisits?:number;zero?:number;missing?:number;firstAt?:string|null;lastAt?:string|null;firstPlayAt?:string|null;lastPlayAt?:string|null;saved?:boolean|null;playlistCount?:number|null}
export interface DetailResult {view:DetailView;subject?:DetailSubject;event?:Row|null;selectedEvent?:Row|null;target?:DetailTarget|null;stats?:DetailStats;lifetimeStats?:DetailStats;summary?:Summary[];columns:Column[];rows:Row[];total:number;offset:number;limit:number;note:string;monthly?:Row[];years?:Row[];topMonths?:Row[];topYears?:Row[];breakdown?:Record<string,Row[]>;related?:Record<string,Row[]>}
export const detailLabel=(view:DetailView)=>({track_detail:t("ui.detail.001"),artist_detail:t("ui.detail.002"),album_detail:t("ui.detail.003"),play_detail:t("ui.detail.004")})[view];
export const identityText=(v?:DetailSubject['identity'])=>v==='uri'?t("ui.detail.005"):v==='fields'?t("ui.detail.006"):v==='event'?t("ui.detail.007"):v==='artist'?t("ui.detail.008"):v==='album'?t("ui.detail.009"):t("ui.detail.010");
