// Entirely synthetic fixtures; no filesystem/database/network access by UI.
import {strict as assert} from 'node:assert';
import {createRequire} from 'node:module';
import {mkdir,readFile} from 'node:fs/promises';
const {chromium}=createRequire(import.meta.url)('playwright');
const ts=createRequire(import.meta.url)('typescript');
const url=process.env.ATLAS_UI_URL||'http://127.0.0.1:1438';assert.match(url,/^http:\/\/127\.0\.0\.1:\d+$/);
const out='.qa/ui-advanced';await mkdir(out,{recursive:true});
function dict(raw){const ast=ts.createSourceFile('dictionary.ts',raw,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);let ex=ast.statements.find(x=>ts.isExportAssignment(x)).expression;while(ts.isAsExpression(ex)||ts.isSatisfiesExpression(ex))ex=ex.expression;const unpack=n=>ts.isObjectLiteralExpression(n)?Object.fromEntries(n.properties.map(p=>[p.name.text,unpack(p.initializer)])):ts.isStringLiteral(n)?n.text:(()=>{throw Error('Unexpected dictionary syntax')})();return unpack(ex);}
const codes=['ja','en','zh-CN','zh-TW','ko'],dicts={};
const domains=await Promise.all(['ui-next','ui-history-update','data-next-errors','data-habits','data-history-update','data-discovery06'].map(async f=>dict(await readFile('src/lib/i18n/'+f+'.ts','utf8'))));
for(const code of codes)dicts[code]=Object.assign({},dict(await readFile('src/lib/i18n/'+code+'.ts','utf8')),...domains.map(d=>d[code]));
for(const domain of domains)for(const code of codes){assert.deepEqual(Object.keys(domain[code]).sort(),Object.keys(domain.ja).sort());for(const [k,v] of Object.entries(domain[code]))assert.deepEqual([...v.matchAll(/\{\w+\}/g)].map(x=>x[0]).sort(),[...domain.ja[k].matchAll(/\{\w+\}/g)].map(x=>x[0]).sort(),code+' '+k);}
function install(){
 const dateRange={from:'2024-01-01',to:'2025-12-28'};
 const ms=7200000,track='spotify:track:'+'A'.repeat(22),other='spotify:track:'+'B'.repeat(22);
 const song={uri:track,title:'Atlas sample 01',artist:'Sample ensemble',album:'Synthetic notes',media:'music',detailKey:{view:'track_detail',opts:{uri:track}}};
 const columns=[{key:'title',label:'Track'},{key:'artist',label:'Artist'},{key:'album',label:'Album'},{key:'ms',label:'Recorded duration',format:'duration'}];
 const stats={events:18,plays:14,plays30:11,ms,days:6,uniqueTracks:5,uniqueArtists:3,msPerCalendarDay:100000,msPerCoveredDay:100000,msPerActiveDay:1200000,zero:1,missing:3};
 const summary=[{label:'Positive records',value:14,unit:'records'},{label:'Listening time',value:ms,unit:'ms'}];
 const page=(view,opts,rows=[],extra={})=>({view,offset:opts.offset??0,limit:opts.limit??40,total:rows.length,rows,columns,summary,note:'Synthetic fixture. No licensed or personal material.',...extra});
 window.__atlasCalls=[];let nextJob=0,jobs={},token='anonymous-preview',lastPreview;
 const preview={source:'extended',counts:{incoming:20,existing:19,added:3,duplicates:12,ambiguous:5,rejected:0,oldOnly:7,removed:0},oldCoverage:{rows:19,firstUtc:1704067200,lastUtc:1764547200},incomingCoverage:{rows:20,firstUtc:1735689600,lastUtc:1766880000},resultCoverage:{rows:22,firstUtc:1704067200,lastUtc:1766880000},oldPrimarySource:'extended',primarySource:'extended',oldPrimaryRows:19,resultPrimaryRows:22,outsidePrimary:{oldRows:0,resultRows:0},accountVerified:false,noChange:false};
 function habits(o){
  const heatmap=Array.from({length:168},(_,i)=>{const v=i%11===0?null:i%7===0?0:((i*17911)%ms);return {weekday:Math.floor(i/24),hour:i%24,ms:v,plays:v?Math.floor(v/100000):0,events:v===null?0:5,zero:v===0?1:0,missing:i%6===0?2:0,eligibleSlots:20,status:v===null?(i%2?'outside':'unknown'):i%6===0?'partial':'known'};});
  const calendar=Array.from({length:91},(_,i)=>({day:new Date(Date.UTC(2025,8,29+i)).toISOString().slice(0,10),ms:i%7?i*50000:null,plays:i%7?3:0,events:i%7?4:0,zero:0,missing:i%10===0?1:0,status:i%7?'known':'empty'}));
  return page('habits',o,[{firstAt:'2025-12-01 09:00:00',lastAt:'2025-12-01 09:21:00',events:3,plays:3,ms:420000}],{coverage:dateRange,range:dateRange,heatmap,calendar,calendarOffset:o.calendarOffset??275,calendarTotal:366,streak:{longestDays:12,longestFrom:'2025-04-01',longestTo:'2025-04-12',currentDays:4,anchorDate:'2025-12-28',lastPositiveDate:'2025-12-28',lastStreakDays:4},sessions:{count:10,gapMinutes:o.sessionGapMinutes,events:18,ms,meanRecordedMs:720000,longestRecordedMs:1800000},breakdown:{media:[{label:'Music',events:10,plays:8,ms}]},columns:[{key:'firstAt',label:'First record'},{key:'lastAt',label:'Last record'},{key:'events',label:'Records'},{key:'ms',label:'Duration',format:'duration'}]});
 }
 function compare(o){
  const a={from:o.from??'2025-12-22',to:o.to??'2025-12-28',coverageStatus:'known',coverageLabel:'Observed',coveredDays:7,calendarDays:7,stats},b={from:o.compareFrom??'2024-12-23',to:o.compareTo??'2024-12-29',coverageStatus:'known',coverageLabel:'Observed',coveredDays:7,calendarDays:7,stats:{...stats,ms:3600000,plays:7}};
  const trends=(p,k)=>Array.from({length:7},(_,i)=>{const d=new Date(p.from+'T00:00:00Z');d.setUTCDate(d.getUTCDate()+i);const key=d.toISOString().slice(0,10);return {key,from:key,to:key,ms:i%4===0?null:i*k,plays:i,status:i%4===0?'unknown':'known',missing:i%4===0?2:0};});
  return page('time_machine',o,[{...song,rankA:1,rankB:2,rankChange:1,msA:ms,msB:3600000,playsA:14,playsB:7,status:'continued'},{...song,uri:other,detailKey:{view:'track_detail',opts:{uri:other}},title:'Atlas sample 02',rankA:null,rankB:1,rankChange:null,msA:null,msB:3600000,status:'out'}],{summary:[{label:'Synthetic negative duration difference',value:-3600000,unit:'ms'}],coverage:dateRange,periodA:a,periodB:b,trendA:trends(a,400000),trendB:trends(b,200000),changes:{continued:1,new:0,out:1,unobserved:0},columns:[...columns.slice(0,3),{key:'rankA',label:'A'},{key:'rankB',label:'B'},{key:'msA',label:'A duration',format:'duration'},{key:'msB',label:'B duration',format:'duration'}]});
 }
 function retention(o){return page('retention',o,[{...song,first:'2025-12-01',last:'2025-12-11',repeat30:true,repeat90:null,eligible30:true,eligible90:false}],{coverage:{first:dateRange.from,last:dateRange.to,knownPositive:14,allPositive:18,unknownPositive:4,sourceLabel:'Extended history'},rates:o.section==='returns'?{}:{repeat30:{eligible:8,hits:3,censored:4,value:0.375,identityIncomplete:1},repeat90:{eligible:3,hits:0,censored:9,value:0}},columns:[...columns.slice(0,3),{key:'first',label:'First record'},{key:'repeat30',label:'Repeat 30d',format:'boolean'},{key:'repeat90',label:'Repeat 31–90d',format:'boolean'}]});}
 function mix(o){const familiar=Math.round(o.count*o.familiarPct/100),fresh=Math.round(o.count*o.newPct/100),rediscovery=o.count-familiar-fresh;return page('mix',o,[{...song,position:1,bucket:'familiar',reason:'Anonymous evidence'}, {...song,title:'Atlas sample 02',uri:other,detailKey:{view:'track_detail',opts:{uri:other}},position:2,bucket:'new',reason:'Anonymous candidate'}],{mix:{seed:o.seed,reference:o.asOf??dateRange.to,requested:{familiar,new:fresh,rediscovery},actual:{familiar:1,new:1,rediscovery:0},shortfall:{familiar:Math.max(0,familiar-1),new:Math.max(0,fresh-1),rediscovery},excluded:{ambiguous:1},historical:!!o.asOf},columns:[{key:'position',label:'#'},...columns.slice(0,3),{key:'bucket',label:'Group'},{key:'reason',label:'Evidence'}]});}
 window.__TAURI_INTERNALS__={invoke:async(cmd,payload={})=>{
  window.__atlasCalls.push({cmd,payload});
  if(cmd==='profiles')return [{id:'p1',name:'Anonymous one'},{id:'p2',name:'Anonymous two'}];
  if(cmd==='online_artwork_enabled')return false;if(cmd==='online_artwork_pause')return null;if(cmd==='cancel_online_artwork')return null;
  if(cmd==='artwork_lookup')return {items:payload.keys.map(key=>({key,source:null,data:null}))};
  if(cmd==='query'){
   const o=payload.opts??{},v=payload.view;
   if(window.__errorView===v)throw 'data.retention.tooLarge';
   if(v==='coverage')return dateRange;if(v==='habits')return habits(o);if(v==='time_machine')return compare(o);if(v==='retention')return retention(o);if(v==='mix')return mix(o);
   if(v==='timeline')return page(v,o,[],{domain:dateRange,coverage:dateRange,range:dateRange,grain:'month',rail:[],columns:[]});
   if(v==='track_detail')return page(v,o,[{...song,id:1,at:'2025-12-01 09:00:00',ms:60000}],{subject:{...song,identity:'uri'},stats,lifetimeStats:stats,monthly:[],years:[],related:{},breakdown:{}});
   return page(v,o,[{...song,id:1,at:'2025-12-01 09:00:00',ms:60000}]);
  }
  if(cmd==='preview_history_update'){if(window.__cancelPicker)return null;const id='j'+(++nextJob);lastPreview={...preview,kind:'history_update_preview',token};jobs[id]={id,phase:'done',done:1,total:1,label:'Preview ready',labelKey:'data.job.historyPreviewReady',result:lastPreview};return id;}
  if(cmd==='apply_history_update'){if(payload.token!==token)throw 'data.import.historyPreviewExpired';const id='j'+(++nextJob);jobs[id]={id,phase:'done',done:1,total:1,label:'Done',labelKey:'data.job.historyUpdateDone',result:{...preview,kind:'history_update'}};return id;}
  if(cmd==='job_status')return jobs[payload.job];if(cmd==='discard_history_update'||cmd==='cancel_job')return null;
  if(cmd==='save_mix')return window.__cancelSave?null:{saved:true};
  throw 'Unexpected IPC: '+cmd;
 }};
}
const errors=[],external=[];
const browser=await chromium.launch({channel:'msedge',headless:true});
async function nav(page,name){await page.locator('nav').getByRole('button',{name,exact:true}).click();await page.getByRole('heading',{name,level:1,exact:true}).waitFor();}
async function fit(page,tag){const x=await page.evaluate(()=>({w:innerWidth,scroll:document.documentElement.scrollWidth}));assert.ok(x.scroll<=x.w+1,tag+' '+JSON.stringify(x));}
async function shot(page,name){await page.evaluate(()=>{document.activeElement?.blur();window.scrollTo(0,0);});await page.screenshot({path:out+'/'+name+'.png',animations:'disabled',fullPage:true});}
let checks=0;
try{
 const context=await browser.newContext({viewport:{width:1440,height:900},locale:'en-US',timezoneId:'America/Los_Angeles'});
 await context.route('**/*',r=>r.request().url().startsWith(url+'/')||r.request().url().startsWith('data:')?r.continue():(external.push(r.request().url()),r.abort()));
 const page=await context.newPage();page.on('pageerror',e=>errors.push(String(e)));await page.addInitScript(install);await page.goto(url);
 for(const code of (process.env.ATLAS_FAST?[]:codes)){const d=dicts[code];await page.locator('#language-select').selectOption(code);
  for(const width of [1440,1100,850,635,375]){await page.setViewportSize({width,height:900});
   for(const theme of ['035','036']){await page.getByRole('button',{name:d['ui.app.'+theme],exact:true}).click();
    for(const [key,selector] of [['habits','.habit-heatmap'],['time','.difference-periods'],['retention','.insight-tile'],['mix','.mix-alloc']]){
     await nav(page,d['ui.next.nav.'+key]);await page.locator(selector).first().waitFor();
     if(key==='mix'){await page.getByRole('button',{name:d['ui.next.mix.generate'],exact:true}).click();await page.locator('.mix-save').waitFor();}
     await fit(page,code+' '+width+' '+theme+' '+key);checks++;
     if(code==='en'&&width===1440&&theme==='035')await shot(page,key+'-1440-en-light');
     if(width===375&&theme==='036')await shot(page,key+'-375-'+code+'-dark');
    }
    await page.getByRole('button',{name:d['ui.next.update.open'],exact:true}).click();await page.getByRole('button',{name:d['ui.next.update.pick'],exact:true}).click();
    await page.locator('.update-confirm').waitFor();assert.equal(await page.locator('.history-update-footer .primary-button').isDisabled(),true);
    await fit(page,code+' '+width+' '+theme+' update');
    if(code==='en'&&width===1440&&theme==='035')await shot(page,'update-1440-en-light');
    await page.getByRole('button',{name:d['ui.next.update.cancel'],exact:true}).click();
    await page.locator('.history-update-dialog').waitFor({state:'detached'});checks++;
   }
  }
 }
 const d=dicts.en;await page.locator('#language-select').selectOption('en');await page.setViewportSize({width:1100,height:900});
 await nav(page,d['ui.next.nav.habits']);await page.locator('.heat-cell').first().focus();await page.keyboard.press('ArrowRight');assert.equal(await page.evaluate(()=>document.activeElement.dataset.heatIndex),'1');
 await page.locator('#habit-gap').selectOption('60');await page.waitForFunction(()=>window.__atlasCalls.some(c=>c.cmd==='query'&&c.payload.view==='habits'&&c.payload.opts.sessionGapMinutes===60));await page.locator('.calendar-cell').first().click();await page.getByRole('button',{name:d['ui.next.common.history'],exact:true}).first().click();await page.getByRole('button',{name:d['ui.app.152'],exact:true}).click();assert.equal(await page.locator('#habit-gap').inputValue(),'60');await page.locator('#media').selectOption('podcast');
 await nav(page,d['ui.next.nav.time']);await page.locator('.difference-periods').waitFor();await page.getByText('−1h 0m',{exact:true}).waitFor();await page.locator('#time-preset').selectOption('custom');await page.locator('#time-media').selectOption('music');
 const dates=page.locator('.insight-dates input');await dates.nth(0).fill('2025-10-01');await dates.nth(1).fill('2025-10-07');await dates.nth(2).fill('2024-10-01');await dates.nth(3).fill('2024-10-07');
 await page.getByRole('button',{name:d['ui.next.time.compare'],exact:true}).click();await page.waitForFunction(()=>window.__atlasCalls.some(c=>c.cmd==='query'&&c.payload.view==='time_machine'&&c.payload.opts.compareFrom==='2024-10-01'));await page.locator('.difference-periods').waitFor();await page.locator('.detail-launch').first().click();
 await page.waitForFunction(()=>window.__atlasCalls.some(c=>c.cmd==='query'&&c.payload.view==='track_detail'&&c.payload.opts.media==='music'&&c.payload.opts.from==='2025-10-01'));
 await page.keyboard.press('Escape');await page.locator('.detail-dialog').waitFor({state:'detached'});
 await page.getByRole('button',{name:d['ui.next.common.history'],exact:true}).first().click();await page.waitForFunction(()=>window.__atlasCalls.some(c=>c.cmd==='query'&&c.payload.view==='history'&&c.payload.opts.media==='music'&&c.payload.opts.from==='2025-10-01'));
 assert.equal(await page.locator('#media').inputValue(),'music');await page.getByRole('button',{name:d['ui.app.152'],exact:true}).click();assert.equal(await dates.nth(2).inputValue(),'2024-10-01');assert.equal(await page.locator('#time-media').inputValue(),'music');
 await nav(page,d['ui.next.nav.mix']);await page.getByRole('button',{name:d['ui.next.mix.generate'],exact:true}).click();const save=page.getByRole('button',{name:d['ui.next.mix.saveCsv'],exact:true});await save.waitFor();await save.click();assert.ok(await page.evaluate(()=>window.__atlasCalls.some(c=>c.cmd==='save_mix'&&c.payload.expectedUris.length===2&&!c.payload.opts.from&&!c.payload.opts.to)));
 await page.locator('#mix-seed').fill('different');assert.equal(await save.isDisabled(),true);
 await page.getByRole('button',{name:d['ui.next.update.open'],exact:true}).click();await page.getByRole('button',{name:d['ui.next.update.pick'],exact:true}).click();await page.locator('.update-confirm input').check();await page.locator('.history-update-footer .primary-button').click();await page.getByRole('heading',{name:d['ui.next.update.done'],exact:true}).waitFor();
 await page.locator('.history-update-footer button').last().click();await page.locator('#profile-select').selectOption('p2');assert.equal(await page.locator('.mix-save').count(),0);
 assert.deepEqual(errors,[]);assert.deepEqual(external,[]);console.log('PASS '+checks+' responsive language/theme views, heat keyboard, history return, compare, mix exact ordered export, preview discard and explicit apply/profile isolation. External requests: 0');
 await context.close();
}finally{await browser.close();}
