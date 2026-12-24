import type {Row,Column,Summary} from './model';
export type DetailView='track_detail'|'artist_detail'|'album_detail'|'play_detail';
export type DetailTarget={view:DetailView;opts:Record<string,unknown>};
export const entityUri=(value:unknown):value is string=>typeof value==='string'&&/^spotify:(?:track|artist|album):[A-Za-z0-9]{22}$/.test(value);
export function validTarget(value:unknown):DetailTarget|undefined {
  if(!value||typeof value!=='object')return;
  const v=value as Record<string,unknown>;
  if(!['track_detail','artist_detail','album_detail','play_detail'].includes(String(v.view))||!v.opts||typeof v.opts!=='object'||Array.isArray(v.opts))return;
  const source=v.opts as Record<string,unknown>,opts:Record<string,unknown>={};
  for(const k of ['uri','media','title','artist','album'])if(source[k]===null||typeof source[k]==='string')opts[k]=source[k];
  for(const k of ['eventId','id'])if(Number.isSafeInteger(source[k])&&Number(source[k])>0)opts[k]=source[k];
  if(v.view==='play_detail'&&!opts.id)return;
  return {view:v.view as DetailView,opts};
}
export function targetFor(row:Row):DetailTarget|undefined {
  const provided=validTarget(row.detailKey);
  if(provided)return provided;
  if(typeof row.id==='number'&&Number.isSafeInteger(row.id)&&row.id>0)return {view:'track_detail',opts:{eventId:row.id}};
  if(entityUri(row.uri)&&row.uri.startsWith('spotify:track:'))return {view:'track_detail',opts:{uri:row.uri}};
}
export type DetailOpen=(target:DetailTarget,row:Row,trigger:HTMLElement,range?:{from:string;to:string})=>void;
export interface DetailSubject {title?:string|null;artist?:string|null;album?:string|null;uri?:string|null;media?:string|null;identity?:'uri'|'fields'|'event'|'artist'|'album';evidence?:string;metadataSource?:string|null;links?:Record<string,DetailTarget>}
export interface DetailStats {source?:string|null;sourceLabel?:string|null;events?:number;plays?:number;plays30?:number;ms?:number|null;days?:number;revisits?:number;zero?:number;missing?:number;firstAt?:string|null;lastAt?:string|null;firstPlayAt?:string|null;lastPlayAt?:string|null;saved?:boolean|null;playlistCount?:number|null}
export interface DetailResult {view:DetailView;subject?:DetailSubject;event?:Row|null;selectedEvent?:Row|null;target?:DetailTarget|null;stats?:DetailStats;lifetimeStats?:DetailStats;summary?:Summary[];columns:Column[];rows:Row[];total:number;offset:number;limit:number;note:string;monthly?:Row[];years?:Row[];topMonths?:Row[];topYears?:Row[];breakdown?:Record<string,Row[]>;related?:Record<string,Row[]>}
export const detailLabel=(view:DetailView)=>({track_detail:'曲詳細',artist_detail:'アーティスト詳細',album_detail:'アルバム詳細',play_detail:'再生記録の詳細'})[view];
export const identityText=(v?:DetailSubject['identity'])=>v==='uri'?'Spotifyの同一IDで集計':v==='fields'?'名称・名義・盤の一致したURIなし記録。実際に同一録音とは限りません。':v==='event'?'識別情報が不足しているため、選択した1記録のみ表示。':v==='artist'?'名義の完全一致グループ':v==='album'?'盤名・名義の完全一致グループ':'取り込まれた記録に基づく集計';
