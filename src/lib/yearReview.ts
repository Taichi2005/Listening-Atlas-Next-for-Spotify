import {t,currentLocale} from "./i18n";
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
 ['top_track',"ui.year-review.057"],['top_artist',"ui.year-review.058"],['top_album',"ui.year-review.059"],['top_genre',"ui.year-review.060"],
 ['club',"ui.year-review.091"],['role',"ui.year-review.092"],['listening_age',"ui.year-review.093"],['sound_status',"ui.year-review.094"],['listening_place',"ui.year-review.095"],['title',"ui.year-review.096"]
] as const;
export const isRank=(category:string)=>category.startsWith('top_');
export const uriKind=(category:string)=>category==='top_track'?'track':category==='top_artist'?'artist':category==='top_album'?'album':'';
export const sourceName=(source?:ReviewRank['source'])=>source==='official'?t("ui.year-review.053"):source==='local'?t("ui.year-review.097"):source==='personal'?t("ui.year-review.025"):'';
