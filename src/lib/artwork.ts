import {t,currentLocale} from "./i18n";
import type { ArtworkKey, ArtworkItem, OnlineArtworkItem, OnlineArtworkPause } from './bridge';
import type { Row } from './model';

export type ArtworkMap = Record<string, ArtworkItem>;
export type OnlineArtworkMap = Record<string, OnlineArtworkItem>;
const id = '[A-Za-z0-9]{22}';
const trackPattern = new RegExp('^(?:spotify:track:)?'+id+'$');
const albumPattern = new RegExp('^spotify:album:'+id+'$');

/** Never infer identities from a title. The analysis backend is the only source of unambiguous keys. */
export function rowArtworkKey(row: Row): ArtworkKey | undefined {
  if (!row.artworkKey || typeof row.artworkKey !== 'object') return;
  const value = row.artworkKey as Record<string,unknown>;
  const track = typeof value.track==='string' && trackPattern.test(value.track) ? value.track : undefined;
  const album = typeof value.album==='string' && value.album.trim() ? value.album.trim() : undefined;
  const artist = typeof value.artist==='string' && value.artist.trim() ? value.artist.trim() : undefined;
  const hasAlbum=!!album && (albumPattern.test(album)||!!artist);
  if (!track && !hasAlbum) return;
  return {...(track?{track}:{}),...(hasAlbum?{album,...(artist?{artist}:{})}:{})};
}
export function artworkToken(key:ArtworkKey):string {
  return JSON.stringify([key.track??null,key.album??null,key.artist??null]);
}
export function rowArtwork(row:Row,items:ArtworkMap):ArtworkItem|undefined {
  const key=rowArtworkKey(row);
  return key ? items[artworkToken(key)] : undefined;
}
export function artworkData(data: unknown):string|undefined {
  // The backend emits only a downscaled PNG. Never let an unvalidated URL become a fetch.
  if (typeof data!=='string'||data.length>1_000_000||!/^data:image\/png;base64,[A-Za-z0-9+/]+={0,2}$/.test(data))return;
  return data;
}
export function scopeKeys(key:ArtworkKey):{scope:'track'|'album';key:ArtworkKey;label:string}[]{
  const scopes:{scope:'track'|'album';key:ArtworkKey;label:string}[]=[];
  if(key.track)scopes.push({scope:'track',key:{track:key.track},label:t("ui.artwork.001")});
  if(key.album&&(key.artist||albumPattern.test(key.album)))scopes.push({scope:'album',key:{album:key.album,...(key.artist?{artist:key.artist}:{})},label:!key.artist&&albumPattern.test(key.album)?t("ui.artwork.002"):t("ui.artwork.003")});
  return scopes;
}
export function sourceLabel(source:ArtworkItem['source']|undefined):string {
  return source==='track'?t("ui.artwork.004"):source==='album'?t("ui.artwork.005"):t("ui.artwork.006");
}


/** Online matching is permitted only for complete, explicit artist/album name pairs. */
export function onlineAlbumKey(key:ArtworkKey|undefined):ArtworkKey|undefined {
  if(!key||typeof key.album!=='string'||typeof key.artist!=='string'||!key.album.trim()||!key.artist.trim())return;
  return {album:key.album.trim(),artist:key.artist.trim()};
}
export function onlineItemFor(key:ArtworkKey|undefined,items:OnlineArtworkMap):OnlineArtworkItem|undefined {
  const album=onlineAlbumKey(key);return album?items[artworkToken(album)]:undefined;
}
export function validMbid(mbid:unknown):mbid is string {
  return typeof mbid==='string'&&/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(mbid);
}
export function statusLabel(item:OnlineArtworkItem|undefined,eligible:boolean,enabled:boolean,busy:boolean):string {
  if(!enabled)return t("ui.artwork.007");
  if(!eligible)return t("ui.artwork.008");
  switch(item?.status){
    case 'found':return artworkData(item.data)&&validMbid(item.mbid)?t("ui.artwork.009"):t("ui.artwork.010");
    case 'ambiguous':return t("ui.artwork.011");
    case 'missing':return t("ui.artwork.012");
    case 'error':return t("ui.artwork.013");
    case 'disabled':return t("ui.artwork.014");
    case 'deferred':return t("ui.artwork.015");
    default:return busy?t("ui.artwork.016"):t("ui.artwork.017");
  }
}
export function onlineImage(item:OnlineArtworkItem|undefined):string|undefined{
  return item?.status==='found'&&item.source==='online'&&validMbid(item.mbid)?artworkData(item.data):undefined;
}


export function isArtworkPause(value:unknown):value is OnlineArtworkPause {
  if(!value||typeof value!=='object')return false;
  const p=value as Record<string,unknown>;
  return ['musicbrainz','coverart'].includes(String(p.provider))
    && ['rate_limited','unavailable','timeout','connection','http','state_error'].includes(String(p.kind))
    && ['global','ip','user_agent','unknown'].includes(String(p.zone))
    && typeof p.retryAt==='number'&&Number.isSafeInteger(p.retryAt)&&p.retryAt>0&&Number.isFinite(new Date(p.retryAt).getTime())
    && (p.httpStatus===null||(typeof p.httpStatus==='number'&&Number.isInteger(p.httpStatus)&&p.httpStatus>=100&&p.httpStatus<=599));
}
export function pauseDescription(p:OnlineArtworkPause):string {
  const provider=p.provider==='musicbrainz'?'MusicBrainz':'Cover Art Archive';
  if(p.kind==='state_error')return t("ui.artwork.018");
  const http=p.httpStatus===null?'':`（HTTP ${p.httpStatus}）`;
  if(p.zone==='global'&&(p.kind==='rate_limited'||p.kind==='unavailable'))return t("ui.artwork.019", {p0:(provider),p1:(http)});
  if(p.kind==='rate_limited')return t("ui.artwork.020", {p0:(provider),p1:(http)});
  if(p.kind==='unavailable')return t("ui.artwork.021", {p0:(provider),p1:(http)});
  if(p.kind==='timeout')return t("ui.artwork.022", {p0:(provider)});
  if(p.kind==='connection')return t("ui.artwork.023", {p0:(provider)});
  return t("ui.artwork.024", {p0:(provider),p1:(http)});
}
export function pauseTime(retryAt:number):string {
  return new Intl.DateTimeFormat(currentLocale().intl,{month:'numeric',day:'numeric',hour:'2-digit',minute:'2-digit',second:'2-digit',hourCycle:'h23'}).format(new Date(retryAt));
}
export function waitClock(ms:number):string {
  const seconds=Math.max(0,Math.ceil(ms/1000));
  const h=Math.floor(seconds/3600),m=Math.floor(seconds%3600/60),s=seconds%60;
  return h?t("ui.artwork.025", {p0:(h),p1:(m)}):m?t("ui.artwork.026", {p0:(m),p1:(String(s).padStart(2,'0'))}):t("ui.artwork.027", {p0:(s)});
}

