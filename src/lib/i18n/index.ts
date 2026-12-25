import {get,writable} from 'svelte/store';
import ja from './ja';
import {analysisErrorDescriptor} from "./data-listening"; import {dayDetailErrorDescriptor} from "./data-day-detail"; import {habitsErrorDescriptor} from "./data-habits";

export const locales=['ja','en','zh-CN','zh-TW','ko'] as const;
export type Locale=typeof locales[number];
export type LanguagePreference=Locale|'auto';
export type Params=Record<string,string|number|boolean|null|undefined>;
type Dict=Record<string,string>;
const files=import.meta.glob(['./en.ts','./ko.ts','./zh-CN.ts','./zh-TW.ts','./data-*.ts','./ui-*.ts'],{eager:true,import:'default'}) as Record<string,unknown>;
const dictionaries:Record<Locale,Dict>={ja:{...ja},en:{},'zh-CN':{},'zh-TW':{},ko:{}};
for(const [path,value] of Object.entries(files)){
 if(!value||typeof value!=='object')continue;
 if(path.startsWith('./data-')||path.startsWith('./ui-')){
   for(const code of locales){const map=(value as Record<string,unknown>)[code];if(map&&typeof map==='object')Object.assign(dictionaries[code],map);}
 }else{
   const code=path.slice(2,-3) as Locale;if(locales.includes(code))Object.assign(dictionaries[code],value);
 }
}
const nativeNames:Record<Locale,string>={ja:'日本語',en:'English','zh-CN':'简体中文','zh-TW':'繁體中文',ko:'한국어'};
export const languageOptions=locales.map(code=>({code,label:nativeNames[code]}));
const prefKey='atlas.language.v1';
export function isLocale(v:unknown):v is Locale{return typeof v==='string'&&locales.includes(v as Locale);}
export function parsePreference(v:unknown):LanguagePreference{return v==='auto'||isLocale(v)?v:'ja';}
export function detectLocale(tags:readonly string[]=[]):Locale{
 for(const tag of tags){const val=String(tag).replaceAll('_','-').toLowerCase();if(/^ja(?:-|$)/.test(val))return 'ja';if(/^ko(?:-|$)/.test(val))return 'ko';if(/^zh(?:-|$)/.test(val))return /(?:^|-)(?:hant|tw|hk|mo)(?:-|$)/.test(val)?'zh-TW':'zh-CN';if(/^en(?:-|$)/.test(val))return 'en';}
 return 'ja';
}
const resolve=(pref:LanguagePreference):Locale=>pref==='auto'?detectLocale(typeof navigator==='undefined'?[]:navigator.languages?.length?navigator.languages:[navigator.language]):pref;
const nativeLocale=(code:Locale)=>({ja:'ja-JP',en:'en-US','zh-CN':'zh-CN','zh-TW':'zh-TW',ko:'ko-KR'})[code];
export function formatNumber(value:number,code:Locale){return new Intl.NumberFormat(nativeLocale(code),{maximumFractionDigits:2}).format(value);}
function translate(code:Locale,key:string,params:Params={},fallback?:string):string{
 const source=dictionaries[code][key]??dictionaries.ja[key]??fallback??key;
 return source.replace(/\{([A-Za-z0-9_]+)\}/g,(full,k)=>Object.prototype.hasOwnProperty.call(params,k)?(typeof params[k]==='number'?formatNumber(params[k] as number,code):String(params[k]??'')):full);
}
function isMessageKey(key:unknown):key is string{return typeof key==='string'&&/^(?:ui|data)\.[\w.-]+$/.test(key)&&Object.prototype.hasOwnProperty.call(dictionaries.ja,key);}
export function localizePayload<T>(value:T,code:Locale):T{
 if(Array.isArray(value))return value.map(v=>localizePayload(v,code)) as T;
 if(value===null||typeof value!=='object')return value;
 const source=value as Record<string,unknown>,out:Record<string,unknown>={};
 for(const [k,v] of Object.entries(source))out[k]=localizePayload(v,code);
 for(const [k,v] of Object.entries(source)){
  if(k.endsWith('Key')&&isMessageKey(v)){
   const field=k.slice(0,-3);if(field&&typeof source[field]==='string'){
    const params=source[field+'Params'];out[field]=translate(code,v,params&&typeof params==='object'&&!Array.isArray(params)?params as Params:{},source[field] as string);
   }
  }else if(k.endsWith('Parts')&&Array.isArray(v)){
   const field=k.slice(0,-5);if(!field||typeof source[field]!=='string'||!v.length)continue;
   const parts=v as {key?:unknown;params?:Params;fallback?:string}[];
   if(parts.every(p=>p&&isMessageKey(p.key)))out[field]=parts.map(p=>translate(code,p.key as string,p.params,p.fallback)).join(typeof source[field+'Separator']==='string'?source[field+'Separator'] as string:' / ');
  }
 }
 return out as T;
}
const reverseJa=new Map(Object.entries(dictionaries.ja).filter(([k])=>k.startsWith('data.import.')||k.startsWith('data.error.')||k.startsWith('data.playlist.')).map(([k,v])=>[v,k]));
export function errorMessageKey(value:unknown):string{
 const raw=typeof value==='string'?value:value instanceof Error?value.message:'';
 return isMessageKey(raw)?raw:reverseJa.get(raw)??habitsErrorDescriptor(raw)?.key??dayDetailErrorDescriptor(raw)?.key??analysisErrorDescriptor(raw)?.key??'data.error.generic';
}
export function errorText(value:unknown,code:Locale):string{
 if(typeof value==='string'){
  if(isMessageKey(value))return translate(code,value);
  const k=reverseJa.get(value);if(k)return translate(code,k);const desc=analysisErrorDescriptor(value)??habitsErrorDescriptor(value)??dayDetailErrorDescriptor(value);if(desc)return translate(code,desc.key,'params' in desc?desc.params as Params:undefined);
 }
 return translate(code,'data.error.generic',{},translate(code,'ui.app.047'));
}
export function formatDate(value:string,code:Locale):string{
 // Canonical date values remain unchanged for IPC/filtering. Only display text is localized.
 if(code==='ja')return value;
 const day=/^(\d{4})-(\d{2})-(\d{2})$/.exec(value),month=/^(\d{4})-(\d{2})$/.exec(value);
 const stamp=/^(\d{4}-\d{2}-\d{2})[ T](\d{2}:\d{2}(?::\d{2})?)$/.exec(value);
 if(day||month){const date=new Date((month?value+'-01':value)+'T00:00:00Z');if(Number.isNaN(date.getTime()))return value;return new Intl.DateTimeFormat(nativeLocale(code),{timeZone:'UTC',year:'numeric',month:'short',...(day?{day:'numeric'}:{})}).format(date);}
 if(stamp){const date=new Date(stamp[1]+'T'+stamp[2]+'+09:00');if(Number.isNaN(date.getTime()))return value;return new Intl.DateTimeFormat(nativeLocale(code),{timeZone:'Asia/Tokyo',year:'numeric',month:'short',day:'numeric',hour:'2-digit',minute:'2-digit',...(stamp[2].length>5?{second:'2-digit'}:{}),hourCycle:'h23'}).format(date);}
 return value;
}
export interface LocaleContext {
 code:Locale; preference:LanguagePreference; intl:string;
 t:(key:string,params?:Params,fallback?:string)=>string;
 text:(value:string)=>string; localize:<T>(value:T)=>T; read:<T>(value:T)=>T;
 number:(value:number)=>string; date:(value:string)=>string; error:(value:unknown)=>string;
}
function context(pref:LanguagePreference):LocaleContext{
 const code=resolve(pref);
 return {code,preference:pref,intl:nativeLocale(code),t:(key,params,fallback)=>translate(code,key,params,fallback),text:v=>isMessageKey(v)?translate(code,v):v,
 localize:v=>localizePayload(v,code),read:v=>v,number:v=>formatNumber(v,code),date:v=>formatDate(v,code),error:v=>errorText(v,code)};
}
function initial():LanguagePreference{try{return parsePreference(localStorage.getItem(prefKey));}catch{return 'ja';}}
export const locale=writable<LocaleContext>(context(initial()));
locale.subscribe(c=>{if(typeof document!=='undefined')document.documentElement.lang=c.code;});
export function setLanguage(v:unknown){const pref=parsePreference(v);try{localStorage.setItem(prefKey,pref);}catch{}locale.set(context(pref));}
if(typeof window!=='undefined')window.addEventListener('languagechange',()=>{if(get(locale).preference==='auto')locale.set(context('auto'));});
export const t=(key:string,params?:Params,fallback?:string)=>get(locale).t(key,params,fallback);
export const currentLocale=()=>get(locale);
export const message=(key:string)=>key;
export const formatDateText=(text:string)=>get(locale).date(text);
export const translateViewText=(value:string)=>get(locale).text(value);
