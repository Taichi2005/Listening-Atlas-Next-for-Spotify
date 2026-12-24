import type {Row} from './model';
export type ReviewMetric={key:string;label:string;value:string|number|null;unit?:string|null};
export type ReviewRank=Row & {rank?:number;name?:string|null;artist?:string|null;uri?:string|null;ms?:number|null;plays?:number;source?:'official'|'local'|'personal'|'identifier'|'unknown'};
export type PersonalNote={year:number;category:string;rank:number;label:string;uri?:string|null;note?:string|null};
export interface YearReviewData {
 years:number[];selectedYear:number|null;
 official:{available:boolean;stats:ReviewMetric[];ranks:{tracks?:ReviewRank[];artists?:ReviewRank[];albums?:ReviewRank[];genres?:ReviewRank[]};identity:{category:string;label:string;value:string;source:'official'|'personal'}[];monthlyArtists?:ReviewRank[]};
 personal:PersonalNote[];
 local:{source:'extended'|'account'|null;earliest?:string|null;latest?:string|null;stats:ReviewMetric[];tracks:ReviewRank[];artists:ReviewRank[];albums:ReviewRank[];months:{month:string|number;ms:number|null;plays:number}[];titles?:{title:string;reason:string}[];coverageNote?:string;previous?:{year:number;stats:ReviewMetric[]}};
 notes?:string[]|string;
}
export const noteCategories=[
 ['top_track','トップ曲'],['top_artist','トップアーティスト'],['top_album','トップアルバム'],['top_genre','トップジャンル'],
 ['club','クラブ'],['role','役割'],['listening_age','リスニング年齢'],['sound_status','サウンドステータス'],['listening_place','リスニング場所'],['title','称号']
] as const;
export const isRank=(category:string)=>category.startsWith('top_');
export const uriKind=(category:string)=>category==='top_track'?'track':category==='top_artist'?'artist':category==='top_album'?'album':'';
export const sourceName=(source?:ReviewRank['source'])=>source==='official'?'公式':source==='local'?'取込済みIDの一致':source==='personal'?'本人補足':'';
