// Anonymous synthetic day-detail regression. All bridge calls are mocked.
import {strict as assert} from 'node:assert';
import {createRequire} from 'node:module';
import {mkdir,readFile} from 'node:fs/promises';
const {chromium}=createRequire(import.meta.url)('playwright');
const ts=createRequire(import.meta.url)('typescript');
const url=process.env.ATLAS_UI_URL||'http://127.0.0.1:1439';assert.match(url,/^http:\/\/127\.0\.0\.1:\d+$/);
const out='.qa/ui-day-detail';await mkdir(out,{recursive:true});
const langs=['ja','en','zh-CN','zh-TW','ko'];
function dict(raw){const ast=ts.createSourceFile('dictionary.ts',raw,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);let ex=ast.statements.find(x=>ts.isExportAssignment(x)).expression;while(ts.isAsExpression(ex)||ts.isSatisfiesExpression(ex))ex=ex.expression;const unpack=n=>ts.isObjectLiteralExpression(n)?Object.fromEntries(n.properties.map(p=>[p.name.text,unpack(p.initializer)])):ts.isStringLiteral(n)?n.text:(()=>{throw Error('Unexpected dictionary syntax')})();return unpack(ex);}
const domains=await Promise.all(['ui-day','data-day-detail'].map(async f=>dict(await readFile('src/lib/i18n/'+f+'.ts','utf8'))));
const dictionaries={};for(const code of langs)dictionaries[code]=Object.assign({},dict(await readFile('src/lib/i18n/'+code+'.ts','utf8')),...domains.map(d=>d[code]));
for(const domain of domains)for(const code of langs){assert.deepEqual(Object.keys(domain[code]).sort(),Object.keys(domain.ja).sort());for(const [k,v] of Object.entries(domain[code]))assert.deepEqual([...v.matchAll(/\{\w+\}/g)].map(x=>x[0]).sort(),[...domain.ja[k].matchAll(/\{\w+\}/g)].map(x=>x[0]).sort(),code+' '+k);}
function mock(){
 const domain={from:'2024-02-01',to:'2024-03-31'},day='2024-02-29',a='spotify:track:'+'A'.repeat(22),b='spotify:track:'+'B'.repeat(22),c='spotify:track:'+'C'.repeat(22);
 const e=(id,at,uri,ms,title='Synthetic track A',media='music')=>({id,at,ts:Date.parse(at.replace(' ','T')+'+09:00')/1000,uri,ms,title,artist:'Anonymous ensemble',album:'Synthetic album',media,source:'extended',platform:'Anonymous platform',skipped:null,shuffle:null,offline:null});
 const records=[
 e(1,'2024-02-28 23:59:59',a,60000),
 e(2,day+' 00:00:00',a,60000),
 e(3,day+' 13:00:00',a,120000),
 e(4,day+' 13:00:00',b,null,'Synthetic track B'),
 e(5,day+' 13:59:59',a,3601000),
 e(6,day+' 13:59:59',null,0),
 e(7,day+' 23:59:59',c,1000,'Synthetic track C'),
 ...Array.from({length:44},(_,i)=>e(100+i,day+' 14:'+String(i).padStart(2,'0')+':00','spotify:track:'+'X'.repeat(19)+String(i).padStart(3,'0'),1000+i*1000,'Synthetic candidate '+i)),
 e(8,'2024-03-01 00:00:00',a,120000)
 ];
 const bounds=(d,h=null,m=null)=>{const base=Date.parse(d+'T00:00:00Z'),lo=base+(h??0)*3600000+(m??0)*60000,hi=lo+(h===null?86400000:m===null?3600000:60000),s=x=>new Date(x).toISOString().slice(0,19).replace('T',' ');return {fromAt:s(lo),toAtExclusive:s(hi)}};
 const selected=(window,kind)=>records.filter(r=>r.at>=window.fromAt&&r.at<window.toAtExclusive&&(!kind||r.media===kind));
 const metrics=rs=>{const known=rs.filter(r=>typeof r.ms==='number');return {ms:known.length?known.reduce((sum,r)=>sum+r.ms,0):null,events:rs.length,plays:rs.filter(r=>r.ms>0).length,plays30:rs.filter(r=>r.ms>=30000).length,zero:rs.filter(r=>r.ms===0).length,missing:rs.length-known.length,status:!rs.length?'empty':!known.length?'unknown':known.length<rs.length?'partial':'known',source:'extended',sourceLabel:'Extended history'};};
 const dayRows=(range,mode)=>{const out=[];let d=new Date(range.from+'T00:00:00Z');while(d.toISOString().slice(0,10)<=range.to){const key=d.toISOString().slice(0,10);if(mode==='month'){const from=key,to=new Date(Date.UTC(d.getUTCFullYear(),d.getUTCMonth()+1,0)).toISOString().slice(0,10);const end=to>range.to?range.to:to;out.push({key:key.slice(0,7),from,to:end,...metrics(records.filter(r=>r.at.slice(0,10)>=from&&r.at.slice(0,10)<=end))});d=new Date(Date.UTC(d.getUTCFullYear(),d.getUTCMonth()+1,1));}else{out.push({key,from:key,to:key,...metrics(selected(bounds(key),'') )});d.setUTCDate(d.getUTCDate()+1);}}return out;};
 const timeline=o=>{
  let range={from:o.rangeFrom??o.from??domain.from,to:o.rangeTo??o.to??domain.to};
  if(o.month){range={from:o.month+'-01',to:new Date(Date.UTC(Number(o.month.slice(0,4)),Number(o.month.slice(5)),0)).toISOString().slice(0,10)};}
  const grain=o.grain==='day'||o.month?'day':o.grain==='month'?'month':o.grain==='week'?'week':(Date.parse(range.to)-Date.parse(range.from))/86400000<=62?'day':'month';
  return {view:'timeline',domain,range,coverage:domain,grain,rail:dayRows(domain,'month'),rows:dayRows(range,grain),summary:[{label:'Synthetic',value:123,unit:'ms'}],columns:[],note:'Anonymous mock'};
 };
 const trackTarget=(row,o,scope)=>({view:'track_detail',opts:{uri:row.uri,from:o.day,to:o.day,...scope,...(o.media?{media:o.media}:{}),...(o.q?{scopeQ:o.q}:{})}});
 const recordTarget=r=>({view:'play_detail',opts:{id:r.id}});
 const known=r=>typeof r.uri==='string'&&/^spotify:track:[A-Za-z0-9]{22}$/.test(r.uri);
 const rowFor=(r,o,scope)=>({...r,identity:known(r)?'uri':'event',recordKey:recordTarget(r),detailKey:known(r)?{...trackTarget(r,o,scope),opts:{...trackTarget(r,o,scope).opts,eventId:r.id}}:recordTarget(r)});
 const cols=[{key:'at',label:'Recorded timestamp (JST)'},{key:'title',label:'Track'},{key:'artist',label:'Artist'},{key:'ms',label:'Duration',format:'duration'}];
 const page=(view,o,rows)=>({view,rows:rows.slice(o.offset??0,(o.offset??0)+(o.limit??40)),columns:cols,summary:[],total:rows.length,offset:o.offset??0,limit:o.limit??40,note:'Anonymous mock'});
 const trackPage=(rs,o,scope)=>{const groups=new Map();for(const r of rs){const key=known(r)?r.uri:'event-'+r.id;const old=groups.get(key)??[];old.push(r);groups.set(key,old);}let list=[...groups.values()].map(group=>{const r=group[0];return {...r,...metrics(group),identity:known(r)?'uri':'event',firstAt:group[0].at,lastAt:group.at(-1).at,detailKey:known(r)?trackTarget(r,o,scope):recordTarget(r),...(known(r)?{}:{recordKey:recordTarget(r)})};});list.sort((x,y)=>o.trackSort==='oldest'?x.firstAt.localeCompare(y.firstAt):o.trackSort==='newest'?y.lastAt.localeCompare(x.lastAt):o.trackSort==='plays'?y.plays-x.plays:(y.ms??-1)-(x.ms??-1));return list;};
 const dayDetail=o=>{
  const h=o.hour??null,m=o.minute??null,scope=bounds(o.day,h,m),full=bounds(o.day),rs=selected(scope,o.media);
  const bins=(n,minuteMode)=>Array.from({length:n},(_,i)=>{const hour=minuteMode?h:i,min=minuteMode?i:null,w=bounds(o.day,hour,min),stat=metrics(selected(w,o.media));return {hour,...(minuteMode?{minute:i}:{}),key:String(hour).padStart(2,'0')+':'+String(min??0).padStart(2,'0'),...w,...stat,...(o.day<'2024-02-28'?{status:'outside'}:{}),partialCoverage:o.day==='2024-02-28'&&hour===23};});
  const list=trackPage(rs,o,scope),sorted=[...rs].sort((x,y)=>o.sort==='newest'?y.ts-x.ts||y.id-x.id:o.sort==='longest'?(y.ms??-1)-(x.ms??-1):x.ts-y.ts||x.id-y.id);
  return {...page('day_detail',o,sorted.map(r=>rowFor(r,o,scope))),day:o.day,hour:h,minute:m,range:{from:o.day,to:o.day},coverage:domain,coverageTime:{firstAt:'2024-02-28 23:59:59',lastAt:'2024-03-01 00:00:00'},selection:scope,stats:metrics(rs),dayStats:metrics(selected(full,o.media)),hours:bins(24,false),minutes:h!==null?bins(60,true):[],tracks:list.slice(o.trackOffset??0,(o.trackOffset??0)+(o.trackLimit??40)),trackColumns:cols,trackTotal:list.length,trackOffset:o.trackOffset??0,trackLimit:o.trackLimit??40,note:'Synthetic recorded timestamps, JST.'};
 };
 window.__dayCalls=[];window.__delayHour=null;window.__failHour=null;
 window.__TAURI_INTERNALS__={invoke:async(cmd,payload={})=>{
  window.__dayCalls.push({cmd,payload});
  if(cmd==='profiles')return [{id:'anon1',name:'Anonymous profile A'},{id:'anon2',name:'Anonymous profile B'}];
  if(cmd==='online_artwork_enabled')return false;
  if(cmd==='online_artwork_pause'||cmd==='cancel_online_artwork')return null;
  if(cmd==='artwork_lookup')return {items:payload.keys.map(key=>({key,source:null,data:null}))};
  if(cmd==='query'){
   const o=payload.opts??{},v=payload.view;
   if(v==='coverage')return domain;
   if(v==='timeline')return timeline(o);
   if(v==='day_detail'){if(o.hour===window.__delayHour)await new Promise(r=>setTimeout(r,400));if(o.hour===window.__failHour&&o.hour!=null)throw 'data.day_detail.error.hour';return dayDetail(o);}
   if(v==='play_detail'){const r=records.find(r=>r.id===o.id);return {...page(v,o,r?[r]:[]),event:r??null,target:r&&known(r)?{view:'track_detail',opts:{uri:r.uri,eventId:r.id}}:null};}
   if(v==='track_detail'){const rs=records.filter(r=>r.uri===o.uri&&(!o.fromAt||r.at>=o.fromAt)&&(!o.toAtExclusive||r.at<o.toAtExclusive));const r=records.find(r=>r.uri===o.uri);return {...page(v,o,rs),subject:{...r,identity:'uri',links:{}},stats:{...metrics(rs),days:1,firstAt:rs[0]?.at,lastAt:rs.at(-1)?.at},lifetimeStats:{...metrics(records.filter(x=>x.uri===o.uri)),days:3},monthly:[],years:[],related:{},breakdown:{}};}
   return page(v,o,[]);
  }
  throw 'Unexpected mock IPC '+cmd;
 }};
}
const errors=[],external=[];
const browser=await chromium.launch({channel:'msedge',headless:true});
const context=await browser.newContext({viewport:{width:1440,height:960},timezoneId:'America/Los_Angeles',locale:'en-US'});
await context.route('**/*',r=>r.request().url().startsWith(url+'/')||r.request().url().startsWith('data:')?r.continue():(external.push(r.request().url()),r.abort()));
const page=await context.newPage();page.on('pageerror',e=>errors.push(String(e)));await page.addInitScript(mock);
const d=dictionaries.en,leap='2024-02-29';
const queryCalls=()=>page.evaluate(()=>window.__dayCalls.filter(c=>c.cmd==='query').map(c=>c.payload));
const hour=n=>page.locator('.day-slot-card:not(.minute) button[data-slot="'+n+'"]');
const minute=n=>page.locator('.day-slot-card.minute button[data-slot="'+n+'"]');
const exact=()=>page.locator('.day-exact-window');
const back=()=>page.locator('.day-back').click();
const openTable=async()=>{await page.locator('[data-day-drill="'+leap+'"]').click();await page.locator('.day-explorer[data-day="'+leap+'"]').waitFor();await page.locator('.day-slot-card:not(.minute) button[data-slot="0"]').waitFor();};
const waitScope=async(h,m=null)=>{await page.waitForFunction(({h,m})=>window.__dayCalls.some(c=>c.cmd==='query'&&c.payload.view==='day_detail'&&(c.payload.opts.hour??null)===h&&(c.payload.opts.minute??null)===m),{h,m});await exact().waitFor();};
async function fit(tag){const size=await page.evaluate(()=>({view:innerWidth,scroll:document.documentElement.scrollWidth}));assert.ok(size.scroll<=size.view+1,tag+JSON.stringify(size));}
async function capture(name){await page.evaluate(()=>{document.activeElement?.blur();document.querySelector('.day-explorer')?.scrollIntoView({block:'start'});});await page.screenshot({path:out+'/'+name+'.png',fullPage:false,animations:'disabled'});}
let checks=0;
try{
 await page.goto(url);await page.locator('#language-select').selectOption('en');await page.locator('.timeline-plot svg').waitFor();
 // Real ECharts month and day bar clicks, not a mocked onClick.
 const monthBar=page.locator('.timeline-plot svg path[fill="#167a61"]').first();await monthBar.scrollIntoViewIfNeeded();let rect=await monthBar.boundingBox();assert.ok(rect);await page.mouse.click(rect.x+rect.width/2,rect.y+rect.height/2);
 await page.locator('[data-day-drill="'+leap+'"]').waitFor();
 const dayBar=page.locator('.timeline-plot svg path[fill="#167a61"]').last();await dayBar.scrollIntoViewIfNeeded();rect=await dayBar.boundingBox();assert.ok(rect);await page.mouse.click(rect.x+rect.width/2,rect.y+rect.height/2);
 await page.locator('.day-explorer[data-day="'+leap+'"]').waitFor();await waitScope(null);
 assert.equal(await page.locator('.day-slot-card:not(.minute) button[data-slot]').count(),24);
 assert.ok((await queryCalls()).some(x=>x.view==='day_detail'&&x.opts.day===leap&&x.opts.rangeFrom==='2024-02-01'&&x.opts.rangeTo===leap));
 // Whole-day tracks and records have independent paging.
 const workPanel=page.locator('.day-list-panel').first(),recordPanel=page.locator('.day-list-panel').last();
 await workPanel.getByRole('button',{name:d['ui.app.174'],exact:true}).first().click();
 await page.waitForFunction(()=>window.__dayCalls.some(c=>c.payload.view==='day_detail'&&c.payload.opts.trackOffset===40&&c.payload.opts.offset===0));
 await recordPanel.getByRole('button',{name:d['ui.app.174'],exact:true}).first().click();
 await page.waitForFunction(()=>window.__dayCalls.some(c=>c.payload.view==='day_detail'&&c.payload.opts.trackOffset===40&&c.payload.opts.offset===40));
 await hour(0).focus();await page.keyboard.press('ArrowRight');assert.equal(await page.evaluate(()=>document.activeElement.dataset.slot),'1');
 await hour(13).click();await waitScope(13);
 await page.locator('.day-minute-details > summary').click();await page.locator('.day-slot-card.minute button[data-slot="59"]').waitFor();
 assert.equal(await page.locator('.day-slot-card.minute button[data-slot]').count(),60);
 await minute(59).click();await waitScope(13,59);
 assert.ok((await queryCalls()).some(x=>x.view==='day_detail'&&x.opts.hour===13&&x.opts.minute===59));
 const unknown=recordPanel.locator('.day-record-launch[data-record-id="6"]');await unknown.waitFor();
 const unknownRow=unknown.locator('xpath=ancestor::tr');assert.equal(await unknownRow.locator('.day-work-launch').count(),0);
 await unknown.click();await page.locator('.detail-dialog').waitFor();assert.ok((await queryCalls()).some(x=>x.view==='play_detail'&&x.opts.id===6));await page.keyboard.press('Escape');await page.locator('.detail-dialog').waitFor({state:'detached'});assert.equal(await unknown.evaluate(el=>document.activeElement===el),true);
 const work=page.locator('.day-work-launch').first();await work.click();await page.locator('.detail-exact-range').waitFor();
 let last=(await queryCalls()).filter(x=>x.view==='track_detail').at(-1);assert.equal(last.opts.fromAt,leap+' 13:59:00');assert.equal(last.opts.toAtExclusive,leap+' 14:00:00');assert.equal(last.opts.from,leap);assert.equal(last.opts.to,leap);
 const dialog=page.locator('.detail-dialog');await dialog.getByRole('button',{name:d['ui.app.103'],exact:true}).click();
 await page.waitForFunction(()=>window.__dayCalls.filter(c=>c.payload.view==='track_detail').at(-1).payload.opts.fromAt===undefined&&window.__dayCalls.filter(c=>c.payload.view==='track_detail').at(-1).payload.opts.from===undefined);
 await dialog.getByRole('button',{name:d['ui.detail-dialog.023'],exact:true}).click();await page.locator('.detail-exact-range').waitFor();
 await page.waitForFunction(()=>window.__dayCalls.filter(c=>c.payload.view==='track_detail').at(-1).payload.opts.fromAt==='2024-02-29 13:59:00');
 await page.keyboard.press('Escape');await dialog.waitFor({state:'detached'});assert.equal(await work.evaluate(el=>document.activeElement===el),true);
 // 23:59 uses the next-day exclusive boundary and must not reveal March 1 records.
 await hour(23).click();await waitScope(23);if(!await page.locator('.day-minute-details').evaluate(el=>el.open))await page.locator('.day-minute-details > summary').click();
 await minute(59).click();await waitScope(23,59);await page.locator('.day-record-launch[data-record-id="7"]').waitFor();assert.equal(await page.locator('.day-record-launch[data-record-id="8"]').count(),0);
 await page.locator('.day-work-launch').first().click();await page.locator('.detail-exact-range').waitFor();
 last=(await queryCalls()).filter(x=>x.view==='track_detail').at(-1);assert.equal(last.opts.fromAt,leap+' 23:59:00');assert.equal(last.opts.toAtExclusive,'2024-03-01 00:00:00');
 await page.keyboard.press('Escape');await dialog.waitFor({state:'detached'});
 // Rapid hour switch and fixed-profile, error and retry guards.
 await page.evaluate(()=>{window.__delayHour=13;});await hour(13).click();await hour(0).click();await page.locator('.day-record-launch[data-record-id="2"]').waitFor();await page.waitForTimeout(450);assert.equal(await page.locator('.day-record-launch[data-record-id="3"]').count(),0);
 await page.evaluate(()=>{window.__failHour=12;});await hour(12).click();await page.getByRole('alert').waitFor();await page.evaluate(()=>{window.__failHour=null;});await page.getByRole('button',{name:d['ui.app.016'],exact:true}).click();await exact().waitFor();
 await back();await page.locator('[data-day-drill="'+leap+'"]').waitFor();assert.equal(await page.locator('#tl-start').inputValue(),'2024-02-01');assert.equal(await page.locator('#tl-end').inputValue(),leap);
 // Keyboard entry restores the exact focused trigger and scroll.
 const trigger=page.locator('[data-day-drill="'+leap+'"]');await trigger.scrollIntoViewIfNeeded();await trigger.focus();const scroll=await page.evaluate(()=>scrollY);await page.keyboard.press('Enter');await page.locator('.day-explorer').waitFor();await back();await trigger.waitFor();assert.equal(await trigger.evaluate(el=>document.activeElement===el),true);assert.ok(Math.abs((await page.evaluate(()=>scrollY))-scroll)<12);
 // Test same filtered scope (no change to rail or grain). A profile change while loading discards the old screen.
 await page.locator('#media').selectOption('music');await page.locator('#tl-start').fill('2024-02-01');await page.locator('#tl-end').fill(leap);await page.locator('#tl-grain').selectOption('day');await page.getByRole('button',{name:d['ui.timeline-explorer.037']??'Show range',exact:true}).click();await openTable();await page.waitForFunction(()=>window.__dayCalls.some(c=>c.payload.view==='day_detail'&&c.payload.opts.media==='music'));
 // All languages, widths, themes and hour/minute layouts.
 for(const code of (process.env.ATLAS_FAST?[]:langs)){const labels=dictionaries[code];await page.locator('#language-select').selectOption(code);
  for(const width of [1440,1100,850,635,375]){await page.setViewportSize({width,height:960});
   for(const theme of ['035','036']){
    await page.getByRole('button',{name:labels['ui.app.'+theme],exact:true}).click();
    await page.locator('.day-whole').click();await exact().waitFor();await fit(code+' '+width+' '+theme+' day');checks++;
    if(width===1440&&code==='en'&&theme==='035')await capture('day-1440-en-light');
    await hour(13).click();await exact().waitFor();await fit(code+' '+width+' '+theme+' hour');checks++;
    if(!await page.locator('.day-minute-details').evaluate(el=>el.open))await page.locator('.day-minute-details > summary').click();await minute(59).waitFor();await minute(59).click();await exact().waitFor();await fit(code+' '+width+' '+theme+' minute');checks++;
    if(width===1440&&code==='en'&&theme==='035')await capture('minute-1440-en-light');if(width===375&&theme==='036')await capture('minute-375-'+code+'-dark');
   }
  }
 }
 await page.locator('#language-select').selectOption('en');await page.locator('#profile-select').selectOption('anon2');await page.locator('.day-explorer').waitFor({state:'detached'});assert.ok((await queryCalls()).some(c=>c.id==='anon2'&&c.view==='timeline'));
 assert.deepEqual(errors,[]);assert.deepEqual(external,[]);
 console.log('PASS '+checks+' responsive day/hour/minute conditions; pointer drill, keyboard, JST midnight and leap day, independent paging, exact record/track detail and full-history reset, stale/error/retry, scope/back/focus/profile; external 0, JS exceptions 0');
}catch(e){console.error('Synthetic fixture diagnostic',JSON.stringify((await queryCalls()).slice(-7)),await page.locator('.day-explorer').innerText().catch(()=>''));await page.screenshot({path:out+'/failure.png'}).catch(()=>{});throw e;}finally{await context.close();await browser.close();}
