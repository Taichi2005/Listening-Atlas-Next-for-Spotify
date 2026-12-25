import { invoke } from '@tauri-apps/api/core';
import {currentLocale,type Params} from './i18n';

export interface Profile { id: string; name: string }
export interface Job { id: string; phase:'running'|'done'|'cancelled'|'error'; done:number; total:number; label:string; labelKey?:string; labelParams?:Params; error?:string; errorKey?:string; errorParams?:Params; result?:any }
/** The frontend never receives ZIP paths or filesystem permissions. */
export const profiles = () => invoke<Profile[]>('profiles');
export const createProfile = (name:string) => invoke<Profile>('create_profile',{name});
export const pickAndImport = (id:string) => invoke<string|null>('pick_and_import',{id,locale:currentLocale().code});
export const status = (job:string) => invoke<Job>('job_status',{job});
export const cancel = (job:string) => invoke<void>('cancel_job',{job});
export const query = (id:string,view:string,opts:Record<string,unknown>={}) => invoke<any>('query',{id,view,opts});
export const mark = (id:string,key:string,value:boolean) => invoke<void>('mark',{id,key,value});
/** Accepts a validated 22-character track ID or Spotify track URI, never an arbitrary URL. */
export const openTrack = (id:string) => invoke<void>('open_track',{id});
export interface ArtworkKey { track?:string|null; album?:string|null; artist?:string|null }
export interface ArtworkItem { key:ArtworkKey; source:'track'|'album'|null; data:string|null }
/** Images are local, bounded, sanitized PNG data URLs, never external URLs or file paths. */
export const artworkLookup = (id:string,keys:ArtworkKey[]) => invoke<{items:ArtworkItem[]}>('artwork_lookup',{id,keys});
export const pickArtwork = (id:string,key:ArtworkKey) => invoke<Omit<ArtworkItem,'key'>|null>('pick_artwork',{id,key,locale:currentLocale().code});
export const removeArtwork = (id:string,key:ArtworkKey) => invoke<void>('remove_artwork',{id,key});
export interface OnlineArtworkPause {
  provider:'musicbrainz'|'coverart';
  kind:'rate_limited'|'unavailable'|'timeout'|'connection'|'http'|'state_error';
  httpStatus:number|null;
  zone:'global'|'ip'|'user_agent'|'unknown';
  retryAt:number;
}
export interface OnlineArtworkItem { key:ArtworkKey; source:'online'|null; data:string|null; mbid:string|null; status:'found'|'ambiguous'|'missing'|'error'|'disabled'|'deferred' }
export const onlineArtworkEnabled = (id:string) => invoke<boolean>('online_artwork_enabled',{id});
export const setOnlineArtwork = (id:string,enabled:boolean) => invoke<void>('set_online_artwork',{id,enabled});
export const onlineArtworkLookup = (id:string,keys:ArtworkKey[]) => invoke<{items:OnlineArtworkItem[];pause:OnlineArtworkPause|null}>('online_artwork_lookup',{id,keys});
export const cancelOnlineArtwork = (id:string) => invoke<void>('cancel_online_artwork',{id});
export const openArtworkSource = (mbid:string) => invoke<void>('open_artwork_source',{mbid});
export const onlineArtworkPause = () => invoke<OnlineArtworkPause|null>('online_artwork_pause');
export const onlineArtworkResume = () => invoke<OnlineArtworkPause|null>('online_artwork_resume');

export const onlineArtworkCached = (id:string,keys:ArtworkKey[]) => invoke<{items:OnlineArtworkItem[];pause:OnlineArtworkPause|null}>('online_artwork_cached',{id,keys});

/** User-click only; backend accepts a canonical Spotify track/artist/album URI. */
export const openEntity=(uri:string)=>invoke<void>('open_entity',{uri});
export const pickAndRefreshWrapped=(id:string)=>invoke<string|null>('pick_and_refresh_wrapped',{id,locale:currentLocale().code});
export const pickAndRefreshTechnical=(id:string)=>invoke<string|null>('pick_and_refresh_technical',{id,locale:currentLocale().code});
export const putWrappedNote=(id:string,year:number,category:string,rank:number,label:string,uri?:string,note?:string)=>invoke<void>('put_wrapped_note',{id,year,category,rank,label,uri:uri??null,note:note??null});
export const removeWrappedNote=(id:string,year:number,category:string,rank:number)=>invoke<void>('remove_wrapped_note',{id,year,category,rank});

export const openWrappedEvidence=(kind:'club'|'role')=>invoke<void>('open_wrapped_evidence',{kind});

// Preview and confirmation are separate IPC actions. No profile mutation on preview.
export const previewHistoryUpdate=(id:string,lang=currentLocale().code)=>invoke<string|null>('preview_history_update',{id,locale:lang});
export const applyHistoryUpdate=(id:string,token:string)=>invoke<string>('apply_history_update',{id,token});
export const discardHistoryUpdate=(id:string,token:string)=>invoke<void>('discard_history_update',{id,token});
/** Save an already-rendered local PNG only after the user selects a destination. */
export const saveStudioImage=(dataUrl:string,lang=currentLocale().code)=>invoke<{saved:true}|null>('save_studio_image',{dataUrl,locale:lang});
/** Rust regenerates the same deterministic list and checks every URI and order before saving. */
export const saveMix=(id:string,opts:Record<string,unknown>,format:'csv'|'uris',expectedUris:string[],lang=currentLocale().code)=>invoke<{saved:true}|null>('save_mix',{id,opts,format,expectedUris,locale:lang});

/** Legacy playlist names: read-only comparison, one-use profile-bound preview, explicit apply. */
export const previewPlaylistRefresh=(id:string,lang=currentLocale().code)=>invoke<string|null>('preview_playlist_refresh',{id,locale:lang});
export const applyPlaylistRefresh=(id:string,token:string)=>invoke<string>('apply_playlist_refresh',{id,token});
export const discardPlaylistRefresh=(id:string,token:string)=>invoke<void>('discard_playlist_refresh',{id,token});