import type {Row} from './model';
import type {LocaleContext} from './i18n';
export interface PlaylistMeta extends Row {listId:number;name?:string|null;title?:string;uri?:string|null;items?:number;dated?:number;nameStatus?:'known'|'missing'|'legacy';nameStatusLabel?:string;}
export type PlaylistSort='id'|'name'|'items';
export interface PlaylistReturn {offset:number;search:string;q:string;scroll?:number;listId?:number;trigger?:HTMLElement;}
export function playlistName(row:Row|null|undefined,id:number|undefined,ctx:LocaleContext):string{
 if(typeof row?.name==='string'&&(row.nameStatus==='known'||row.name.trim()))return row.name; // Original user value, not a translation key.
 if(typeof row?.title==='string'&&row.title.trim())return row.title;
 return ctx.t('ui.app.139')+(id!==undefined?' '+ctx.number(id):'');
}
export function playlistStatus(row:Row|undefined,ctx:LocaleContext):string{
 if(row?.nameStatus==='legacy')return ctx.t('ui.playlist.legacy');
 if(row?.nameStatus==='missing')return ctx.t('ui.playlist.missing');
 return '';
}
export interface PlaylistRestoreResult {
 kind:'playlist_refresh_preview'|'playlist_refresh';
 token?:string; lists:number;items:number;namedLists:number;missingNames:number;emptyLists:number;heldEmptyLists:number;
 alreadyKnown:number;toRestore:number;restorableNamedLists:number;changed:number|boolean;noChange:boolean;
 match:'normalized_items'|'known_playlist_zip';knownAccountReceipt:boolean;accountVerified:false;
}
export function validRestoreResult(value:unknown,preview:boolean):value is PlaylistRestoreResult{
 if(!value||typeof value!=='object')return false;const v=value as PlaylistRestoreResult;
 const counts=['lists','items','namedLists','missingNames','emptyLists','heldEmptyLists','alreadyKnown','toRestore','restorableNamedLists'] as const;
 return v.kind===(preview?'playlist_refresh_preview':'playlist_refresh')&&(!preview||v.toRestore===0||typeof v.token==='string'&&v.token.length>0)&&
 counts.every(k=>Number.isSafeInteger(v[k])&&v[k]>=0)&&v.namedLists+v.missingNames===v.lists&&v.restorableNamedLists<=v.toRestore&&v.heldEmptyLists<=v.emptyLists&&
 ['normalized_items','known_playlist_zip'].includes(v.match)&&v.accountVerified===false;
}
