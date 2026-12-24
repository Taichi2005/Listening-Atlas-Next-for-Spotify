// Anonymous browser verification for language changes, dynamic payload localization and responsive layout.
// All bridge calls below are mocked. No profile DB or external service is opened.
import {strict as assert} from 'node:assert';
import {createRequire} from 'node:module';
import {mkdir,readFile} from 'node:fs/promises';
const {chromium}=createRequire(import.meta.url)('playwright');
const url=process.env.ATLAS_UI_URL||'http://127.0.0.1:1437';
assert.match(url,/^http:\/\/127\.0\.0\.1:\d+$/);
const out='.qa/ui-i18n';await mkdir(out,{recursive:true});
const codes=['ja','en','zh-CN','zh-TW','ko'];
const ts=createRequire(import.meta.url)('typescript'),dictionaries={};
function objectFromTs(source){const ast=ts.createSourceFile('dictionary.ts',source,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);let expr=ast.statements.find(x=>ts.isExportAssignment(x))?.expression;assert.ok(expr,'default dictionary export missing');while(ts.isAsExpression(expr)||ts.isSatisfiesExpression(expr))expr=expr.expression;return JSON.parse(expr.getText(ast).replace(/,\s*([}\]])/g,(_,closer)=>closer));}
for(const code of codes)dictionaries[code]=objectFromTs(await readFile('src/lib/i18n/'+code+'.ts','utf8'));
for(const f of ['data-listening','data-import','data-insights']){
 const domain=objectFromTs(await readFile('src/lib/i18n/'+f+'.ts','utf8'));
 for(const code of codes)Object.assign(dictionaries[code],domain[code]);
}
const keys=Object.keys(dictionaries.ja).sort();
const params=v=>[...v.matchAll(/\{([A-Za-z0-9_]+)\}/g)].map(x=>x[1]).sort().join('|');
for(const code of codes){assert.deepEqual(Object.keys(dictionaries[code]).sort(),keys);for(const key of keys)assert.equal(params(dictionaries[code][key]),params(dictionaries.ja[key]),code+' '+key);}

function mock(){
  const track='spotify:track:'+'Z'.repeat(21)+'1',track2='spotify:track:'+'Z'.repeat(21)+'2',artistUri='spotify:artist:'+'Y'.repeat(21)+'1',albumUri='spotify:album:'+'X'.repeat(21)+'1';
  const target=(uri,eventId)=>({view:'track_detail',opts:{...(uri?{uri}:{}),...(eventId?{eventId}:{})}});
  const artistTarget={view:'artist_detail',opts:{media:'music',artist:'匿名名義 A'}};
  const albumTarget={view:'album_detail',opts:{media:'music',artist:'匿名名義 A',album:'合成盤 A'}};
  const song={title:'同名合成曲',artist:'匿名名義 A',album:'合成盤 A',uri:track,media:'music',detailKey:target(track),ms:8640000,plays:42,plays30:20,days:12,saved:true};
  const other={...song,artist:'匿名名義 B',album:'合成盤 B',uri:track2,detailKey:target(track2),ms:60000,plays:2};
  const events=Array.from({length:72},(_,i)=>({...song,id:i+1,at:'2025-12-'+String(i%28+1).padStart(2,'0')+' 12:34',ms:180000,platform:'合成デバイス',skipped:0,shuffle:0,offline:0,reason_start:'trackdone',reason_end:'trackdone',source:'extended',detailKey:target(track,i+1),recordKey:{view:'play_detail',opts:{id:i+1}}}));
  events[1]={...other,id:2,at:'2025-12-02 12:34',detailKey:target(track2,2)};
  events[2]={...song,title:'識別不明の合成記録',id:3,uri:null,artist:null,album:null,ms:null,detailKey:target(null,3)};
  const basic=[{key:'title',label:'曲名'},{key:'artist',label:'名義'},{key:'album',label:'アルバム'},{key:'ms',label:'再生時間',format:'duration'}];
  const eventColumns=[{key:'at',label:'再生日時（JST）'},...basic,{key:'platform',label:'環境'}];
  const stats={events:44,plays:42,plays30:20,ms:8640000,days:12,revisits:11,zero:1,missing:1,firstAt:'2025-01-01 10:00',lastAt:'2025-12-31 20:00',firstPlayAt:'2025-01-01 10:00',lastPlayAt:'2025-12-31 20:00',saved:true,playlistCount:3,source:'extended',sourceLabel:'長期履歴'};
  const notes={p1:[],p2:[]};
  let jobKind='';
  window.__reviewCalls=[];window.__noteDelay=0;
  const col=(key,label,format)=>({key,label,format});
  const page=(view,rows,opts,columns=basic)=>({view,rows:rows.slice(opts.offset||0,(opts.offset||0)+(opts.limit||40)),total:rows.length,offset:opts.offset||0,limit:opts.limit||40,columns,summary:[],note:'匿名合成データのみ。'});
  function timeline(opts){
    const domain={from:'2025-01-01',to:'2025-12-31'};
    const rail=Array.from({length:12},(_,i)=>{const key='2025-'+String(i+1).padStart(2,'0');return {key,from:key+'-01',to:new Date(Date.UTC(2025,i+1,0)).toISOString().slice(0,10),ms:1800000+i*600000,plays:i+1,events:i+2,zero:0,missing:1,status:'partial'};});
    return {view:'timeline',domain,range:domain,coverage:domain,grain:'month',rail,rows:rail,summary:[{label:'再生時間',value:rail.reduce((n,x)=>n+x.ms,0),unit:'ms'},{label:'再生回数',value:rail.reduce((n,x)=>n+x.plays,0),unit:'回'},{label:'履歴記録',value:rail.reduce((n,x)=>n+x.events,0),unit:'件'}],topTrack:song,topArtist:{title:'匿名名義 A',artist:'匿名名義 A',ms:10000000,detailKey:artistTarget},coverageSources:[{source:'extended',firstAt:'2025-01-01',lastAt:'2025-12-31',events:rail.reduce((n,x)=>n+x.events,0),selectedEvents:rail.reduce((n,x)=>n+x.events,0)},{source:'account',firstAt:'2025-06-01',lastAt:'2025-12-31',events:24,selectedEvents:24}],columns:[],note:'匿名・非加算資料'};
  }
  function yearReview(id,y){
    const year=y??2026,personal=notes[id].filter(n=>n.year===year);const yearMonths=Array.from({length:12},(_,i)=>({month:i+1,ms:1200000+(i*834001)%8000000,plays:18+i*4}));
    const genreNote=personal.find(n=>n.category==='top_genre'&&n.rank===1);
    return {view:'year_review',years:[2026,2025,2024],selectedYear:year,official:{available:year!==2024,extendedFieldsPresent:true,stats:[{key:'minutes',label:'公式 再生時間',value:3210,unit:'分'},{key:'artist_count',label:'公式 アーティスト数',value:45,unit:'組'}],ranks:{
      tracks:[{rank:1,name:'公式合成曲 A',uri:track,source:'official'},{rank:2,name:null,uri:track2,source:'identifier'}],artists:[{rank:1,name:'公式匿名名義 A',uri:artistUri,source:'local'}],albums:[{rank:1,name:'公式合成盤 A',uri:albumUri,source:'official'}],genres:[{rank:1,name:genreNote?.label??null,uri:null,identifier:'spotify:genre:concept-anonymous-a',source:genreNote?'personal':'identifier'}, {rank:2,name:null,uri:null,identifier:'spotify:genre:concept-anonymous-b',source:'identifier',nameCandidate:'同年度の合成語',candidateEvidence:'架空参考根拠'}]},
      identity:[{category:'club',label:'クラブ',value:'公式確認済みの架空名称',source:'official',rawCode:'anonymous_code',nameEvidence:'架空公式根拠'}],monthlyArtists:[{month:'2026-01',rank:1,name:'匿名名義 A',source:'local'}]},
      personal,local:{source:'extended',earliest:year+'-01-01',latest:year+'-12-31',stats:[{key:'ms',label:'再生時間',value:yearMonths.reduce((n,x)=>n+x.ms,0),unit:'ms'},{key:'plays',label:'再生回数',value:yearMonths.reduce((n,x)=>n+x.plays,0),unit:'回'},{key:'days',label:'再生した日',value:97,unit:'日'}],tracks:[{...song,rank:1,name:song.title},{...other,title:null,rank:2,name:null,ms:60000,plays:2}],artists:[{rank:1,name:'匿名名義 A',ms:10000000,plays:55,uri:artistUri,detailKey:artistTarget}],albums:[{rank:1,name:'合成盤 A',artist:'匿名名義 A',ms:7200000,plays:40,uri:albumUri,detailKey:albumTarget}],months:yearMonths,titles:[{title:'独自集計：繰り返し聴いた1曲',reason:'同じ曲IDの再生時間が多い記録。公式称号ではありません。'}],coverageNote:'匿名の長期履歴（収録範囲内）。公式統計とは期間・定義が異なります。',previous:{year:year-1,stats:[{key:'ms',label:'再生時間',value:54000000,unit:'ms'},{key:'plays',label:'再生回数',value:360,unit:'回'},{key:'days',label:'再生した日',value:85,unit:'日'}]}}};
  }
  function charts(){
    const points=(key,values,counts)=>values.map((value,i)=>({label:['2025-01','2025-02','2025-03'][i],value,count:counts?.[i]??null,observed:i===1?0:8,eligible:i===1?0:10,missing:i===1?0:2,source:'合成安全イベント'}));
    const spec=(id,title,kind,unit,series)=>({id,title,kind,unit,series,note:'合成観測。音質や実回線を断定しません。',truncated:false,range:{from:'2025-01-01',to:'2025-03-31',totalPeriods:3,shownPeriods:3},observedRange:{observedFrom:'2025-01-02',observedTo:'2025-03-15'}});
    return [{...spec('file-composition','選択ビットレートの構成','stacked100','%',[{key:'bps-320000',label:'320 kbps',points:points('bps-320000',[60,null,70],[6,null,7])},{key:'bps-160000',label:'160 kbps',points:points('bps-160000',[20,null,10],[2,null,1])},{key:'missing',label:'未記録',points:points('missing',[20,null,20],[2,null,2])}]),summary:{eligible:20,observed:16,missing:4,top:[{key:'bps-320000',label:'320 kbps',count:13,value:65}]}},
      {...spec('file-compare','希望と選択の比較','bar','%',[{key:'target',label:'希望',points:points('target',[50,null,40],[5,null,4])},{key:'actual',label:'選択',points:points('actual',[60,null,70],[6,null,7])}]),comparison:{eligible:20,paired:16,equal:10,lower:4,higher:2,missing:4}},
      spec('delay','転送時間の推移','line','ms',[{key:'cdn',label:'転送時間',points:points('cdn',[15,null,27])},{key:'resolve',label:'名前解決',points:points('resolve',[6,null,8])}])];
  }
  window.__TAURI_INTERNALS__={invoke:async(cmd,args={})=>{
    window.__reviewCalls.push({cmd,args});const {id,view,opts={}}=args;
    switch(cmd){
      case 'profiles':return [{id:'p1',name:'匿名 A'},{id:'p2',name:'匿名 B'}];
      case 'online_artwork_enabled':return false;
      case 'online_artwork_pause':case 'online_artwork_resume':case 'cancel_online_artwork':return null;
      case 'artwork_lookup':return {items:args.keys.map(key=>({key,source:null,data:null}))};
      case 'open_entity':case 'open_track':return null;
      case 'put_wrapped_note':{await new Promise(r=>setTimeout(r,window.__noteDelay));notes[id]=notes[id].filter(n=>n.year!==args.year||n.category!==args.category||n.rank!==args.rank);notes[id].push({year:args.year,category:args.category,rank:args.rank,label:args.label,uri:args.uri,note:args.note});return null;}
      case 'remove_wrapped_note':notes[id]=notes[id].filter(n=>n.year!==args.year||n.category!==args.category||n.rank!==args.rank);return null;
      case 'pick_and_refresh_wrapped':jobKind='wrapped_refresh';return 'job-wrap';
      case 'pick_and_refresh_technical':jobKind='technical_refresh';return 'job-tech';
      case 'job_status':return {id:'fixture-job',phase:'done',done:1,total:1,label:'更新完了',result:{kind:jobKind,eventsBefore:20,eventsAfter:20,metricsBefore:32,metricsAfter:40}};
      case 'query':{
        if(view==='coverage')return {from:'2025-01-01',to:'2025-12-31'};
        if(view==='timeline')return timeline(opts);
        if(view==='year_review')return yearReview(id,opts.year);
        if(view==='wrapped')return {...page(view,[song],opts),years:[2026,2025,2024]};
        if(view==='play_detail'){const event=events.find(e=>e.id===opts.id);return {...page(view,event?[event]:[],opts,eventColumns),event,target:event?target(event.uri,event.id):null};}
        if(['track_detail','artist_detail','album_detail'].includes(view)){
          const event=events.find(e=>e.id===opts.eventId),unknown=event?.id===3;
          const subject={title:view==='track_detail'?(unknown?'識別不明の合成記録':event?.title??song.title):view==='artist_detail'?'匿名名義 A':'合成盤 A',artist:'匿名名義 A',album:'合成盤 A',uri:unknown?null:view==='track_detail'?opts.uri??event?.uri??track:view==='artist_detail'?artistUri:albumUri,identity:unknown?'event':view==='track_detail'?'uri':view==='artist_detail'?'artist':'album',evidence:'匿名fixtureの一致根拠',links:{track:target(track),artist:artistTarget,album:albumTarget}};
          const rows=unknown?[event]:events.filter(r=>r.uri===(opts.uri??track)).filter(r=>!opts.q||r.title.includes(opts.q));
          return {...page(view,rows,opts,eventColumns),subject,selectedEvent:event,stats:unknown?{...stats,events:1,ms:null,plays:0,missing:1,saved:null}:stats,lifetimeStats:{...stats,ms:18000000,plays:88},monthly:[{key:'2025-01',ms:360000,events:6,missing:0},{key:'2025-02',ms:null,events:1,missing:1}],breakdown:{skipped:[{label:'いいえ',key:0,count:43}],platform:[{key:'合成デバイス',label:'合成デバイス',count:44}]},related:{artists:[{title:'匿名名義 A',detailKey:artistTarget,ms:8640000}],albums:[{title:'合成盤 A',detailKey:albumTarget,ms:8640000}]},note:'選択範囲・曲識別子の確認可能な記録のみ。'};
        }
        if(view==='technical')return {...page(view,[{metric:'合成指標',mean:320000,observed:8,eligible:10}],opts,[col('metric','指標'),col('mean','平均'),col('observed','観測数'),col('eligible','母数')]),charts:charts()};
        const rows=view==='history'?events:view==='rankings'?[song,other]:[song];
        return page(view,rows.filter(r=>!opts.q||r.title.includes(opts.q)),opts,view==='history'?eventColumns:basic);
      }
      default:throw new Error('Unexpected mock: '+cmd);
    }
  }};
}

function dynamicFixture(){
 const base=window.__TAURI_INTERNALS__.invoke;
 const keyByField={title:'data.listening.label.title',artist:'data.listening.label.artist',album:'data.listening.label.album',ms:'data.listening.label.playtime',at:'data.listening.label.at_jst',plays:'data.listening.label.plays',media:'data.listening.label.media',rank:'data.listening.label.rank'};
 const cells=rows=>rows?.map(r=>({...r,labelKey:keyByField[r.key]??r.labelKey}));
 const labels={回:'plays',件:'events',日:'active_days',分:'total_time',組:'artists_heard'},units={回:'times',件:'records',日:'days',分:'minutes',組:'groups'};const walkSummary=rows=>rows?.map(r=>({...r,labelKey:r.unit==='ms'?'data.listening.label.playtime':labels[r.unit]?'data.listening.label.'+labels[r.unit]:r.labelKey,unitKey:units[r.unit]?'data.listening.unit.'+units[r.unit]:r.unitKey}));
 window.__TAURI_INTERNALS__.invoke=async(cmd,args)=>{
  if(cmd==='pick_and_import'&&window.__importFail){window.__reviewCalls.push({cmd,args});return 'fixture-job';}
  if(cmd==='job_status'&&window.__importFail)return {id:'fixture-job',phase:'error',done:1,total:3,label:'取込できませんでした',labelKey:'data.job.failed',error:'処理を完了できませんでした。',errorKey:'data.error.generic'};
  const r=await base(cmd,args);
  if(cmd!=='query')return r;
  if(!r||typeof r!=='object')return r;
  if(r.columns)r.columns=cells(r.columns);
  if(r.summary)r.summary=walkSummary(r.summary);
  if(args.view==='history'){
   r.note='匿名前提';r.noteKey='data.discovery.candidateScope';if(!args.opts?.from&&!args.opts?.to&&r.rows?.length>1){r.rows[0].at='2025-12-31 23:59:59';r.rows[1].at='2026-01-01 00:00:00';}
  }
  if(args.view==='technical'&&r.charts?.length){
   r.charts[0].title='ファイル選択のビットレート';r.charts[0].titleKey='data.tech.fileBitrate';
   r.charts[0].note='ファイル選択の平均';r.charts[0].noteKey='data.tech.fileMeanNote';
   r.charts[0].series[2].label='未記録';r.charts[0].series[2].labelKey='data.tech.missing';for(const spec of r.charts)for(const series of spec.series)for(const point of series.points){point.source='ファイル選択';point.sourceKey='data.tech.fileSelection';}
  }
  if(args.view==='timeline'){
   r.summary=walkSummary(r.summary);r.noteKey='data.listening.note.timeline';
  }
  if(args.view==='year_review'){
   r.local.stats=walkSummary(r.local.stats);
   r.official.stats=walkSummary(r.official.stats);r.local.coverageNoteKey='data.listening.note.year_local';if(r.local.previous?.stats)r.local.previous.stats=walkSummary(r.local.previous.stats);r.local.titles=[{title:'お気に入りリピーター',titleKey:'data.wrapped.title.repeater',reason:'最上位1曲の割合',reasonKey:'data.wrapped.title.repeater_reason',reasonParams:{percent:16.2}}];r.official.identity=[{category:'club',label:'クラブ',labelKey:'data.listening.label.club',value:'Demo club (synthetic)',source:'official',rawCode:'anonymous_code'}];
  }
  if(args.view==='discovery'&&r.rows?.length)r.rows=r.rows.map(row=>({...row,reason:'保存済み / 推薦に3枠掲載',reasonParts:[{key:'data.discovery.savedReason'},{key:'data.discovery.recommendReason',params:{rec:3,channels:2}}],reasonSeparator:' / ',score:4,marked:false,source:'保存',sourceKey:'data.discovery.saved'}));
  return r;
 };
}
const browser=await chromium.launch({channel:'msedge',headless:true});
const errors=[],external=[],views=['ui.model.007','ui.model.010','ui.model.012','ui.model.014','ui.app.139','ui.model.018','ui.model.020','ui.import-result-summary.009'];
let checks=0;
try{
 const ctx=await browser.newContext({viewport:{width:1440,height:900},locale:'ja-JP',timezoneId:'America/Los_Angeles'});
 await ctx.route('**/*',r=>r.request().url().startsWith(url+'/')?r.continue():(external.push(r.request().url()),r.abort()));
 const page=await ctx.newPage();page.on('pageerror',e=>errors.push(e.message));
 await page.addInitScript({content:'('+mock.toString()+')();('+dynamicFixture.toString()+')();'});await page.goto(url);
 const nav=async(key,code)=>{const name=dictionaries[code][key];await page.getByRole('navigation').getByRole('button',{name,exact:true}).click();await page.getByRole('heading',{name,exact:true,level:1}).waitFor();};
 const switchLang=async code=>{await page.locator('#language-select').selectOption(code);await page.waitForFunction(v=>document.documentElement.lang===v,code);};
 await page.getByRole('heading',{name:dictionaries.ja[views[0]],exact:true,level:1}).waitFor();
 assert.equal(await page.locator('#language-select').inputValue(),'ja','default is Japanese');
 await nav(views[2],'ja');await page.getByText('同名合成曲',{exact:true}).first().waitFor();
 await switchLang('en');const jstStamp=new Intl.DateTimeFormat('en-US',{timeZone:'Asia/Tokyo',year:'numeric',month:'short',day:'numeric',hour:'2-digit',minute:'2-digit',second:'2-digit',hourCycle:'h23'});await page.getByText(jstStamp.format(new Date('2025-12-31T23:59:59+09:00')),{exact:true}).first().waitFor();await page.getByText(jstStamp.format(new Date('2026-01-01T00:00:00+09:00')),{exact:true}).first().waitFor();await switchLang('ja');
 await page.locator('#date-from').fill('2025-12-01');await page.locator('#date-to').fill('2025-12-31');
 await page.waitForFunction(()=>window.__reviewCalls.some(c=>c.cmd==='query'&&c.args.view==='history'&&c.args.opts.to==='2025-12-31'));
 await page.waitForTimeout(250);
 const before=await page.evaluate(()=>window.__reviewCalls.filter(c=>c.cmd==='query'||c.cmd==='online_artwork_lookup').length);
 for(const lang of codes){
  await switchLang(lang);await page.getByRole('heading',{name:dictionaries[lang][views[2]],exact:true,level:1}).waitFor();
  await page.getByText('同名合成曲',{exact:true}).first().waitFor();
  assert.equal(await page.locator('#date-from').inputValue(),'2025-12-01');assert.equal(await page.locator('#date-to').inputValue(),'2025-12-31');assert.equal(await page.locator('#profile-select').inputValue(),'p1');
  await page.getByText(dictionaries[lang]['data.listening.label.at_jst'],{exact:true}).first().waitFor();
  await page.getByText(dictionaries[lang]['data.discovery.candidateScope'],{exact:true}).first().waitFor();
  assert.equal(await page.evaluate(()=>window.__reviewCalls.filter(c=>c.cmd==='query'||c.cmd==='online_artwork_lookup').length),before,'locale change must not query or fetch artwork');
  assert.equal(await page.evaluate(()=>localStorage.getItem('atlas.language.v1')),lang);
 }
 await page.reload();await page.waitForFunction(()=>document.documentElement.lang==='ko');
 assert.equal(await page.locator('#language-select').inputValue(),'ko');
 for(const lang of codes){
   await switchLang(lang);const d=dictionaries[lang];
   for(const width of [1440,1100,850,635,375]){
    await page.setViewportSize({width,height:900});
    for(const theme of ['ui.app.035','ui.app.036']){
     await page.getByRole('button',{name:d[theme],exact:true}).click();
     for(const key of views){
      await nav(key,lang);
      if(key===views[0]){await page.locator('.timeline-summary,.timeline-plot').first().waitFor();await page.getByText(d['data.listening.label.plays'],{exact:true}).first().waitFor();}
      if(key===views[5]){await page.locator('.review-hero').waitFor();await page.getByText(d['data.wrapped.title.repeater'],{exact:true}).waitFor();}
      if(key===views[7]){await page.locator('.technical-plot svg').first().waitFor();await page.getByRole('heading',{name:d['data.tech.fileBitrate'],exact:true}).waitFor();}
      if(key===views[2])await page.getByText('同名合成曲',{exact:true}).first().waitFor();
      if(key===views[6])await page.getByText(d['data.discovery.savedReason'],{exact:false}).first().waitFor();
      const layout=await page.evaluate(()=>({w:innerWidth,s:document.documentElement.scrollWidth,keys:[document.body.innerText,...Array.from(document.querySelectorAll('[aria-label],[title]')).flatMap(e=>[e.getAttribute('aria-label')??'',e.getAttribute('title')??''])].filter(x=>/\b(?:ui|data)\.[\w.-]+/.test(x)).length}));
      assert.ok(layout.s<=layout.w+1,lang+' '+width+' '+key+' overflow '+layout.s);assert.equal(layout.keys,0,lang+' '+key+' untranslated key');
      checks++;
      if(width===1440&&theme==='ui.app.035'&&key===views[0]){await page.evaluate(()=>window.scrollTo(0,0));await page.screenshot({path:out+'/'+lang+'-overview.png',fullPage:true});}
      if(width===1100&&theme==='ui.app.036'&&key===views[7])await page.locator('.tech-chart-card').first().screenshot({path:out+'/'+lang+'-technical.png'});
      if(width===375&&theme==='ui.app.035'&&key===views[5]){await page.evaluate(()=>window.scrollTo(0,0));await page.screenshot({path:out+'/'+lang+'-year-small.png',fullPage:true});}
     }
    }
   }
   await page.setViewportSize({width:1440,height:900});await nav(views[2],lang);
   await page.locator('.detail-launch').first().click();const dialog=page.getByRole('dialog',{name:d['ui.detail.001'],exact:true});await dialog.waitFor();await dialog.getByText('同名合成曲',{exact:true}).first().waitFor();if(lang==='en'){const play=dialog.locator('[data-detail-focus^="play:"]').first();await play.waitFor();const focusKey=await play.getAttribute('data-detail-focus');await play.click();await page.getByRole('dialog',{name:d['ui.detail.004'],exact:true}).waitFor();await page.evaluate(()=>{const el=document.querySelector('#language-select');el.value='ko';el.dispatchEvent(new Event('change',{bubbles:true}));});await page.getByRole('dialog',{name:dictionaries.ko['ui.detail.004'],exact:true}).waitFor();await page.getByRole('button',{name:dictionaries.ko['ui.detail-dialog.013'],exact:true}).click();await page.getByRole('dialog',{name:dictionaries.ko['ui.detail.001'],exact:true}).waitFor();await page.waitForFunction(k=>document.activeElement?.dataset.detailFocus===k,focusKey);await page.keyboard.press('Escape');await page.getByRole('dialog').waitFor({state:'hidden'});}else{await page.keyboard.press('Escape');await dialog.waitFor({state:'hidden'});}
   await page.locator('#language-select').selectOption(lang);
   await page.evaluate(()=>window.__importFail=true);await page.getByRole('button',{name:d['ui.app.069'],exact:true}).click();
   await page.getByText(d['data.error.generic'],{exact:true}).waitFor();
   await page.getByRole('button',{name:d['ui.app.082'],exact:true}).click();
   await page.evaluate(()=>window.__importFail=false);
 }
 assert.equal(await page.evaluate(()=>window.__reviewCalls.some(c=>c.cmd==='online_artwork_lookup')),false);
 await ctx.close();
 for(const [browserLocale,stored,expected] of [['zh-HK','auto','zh-TW'],['zh-CN','auto','zh-CN'],['fr-FR','auto','ja'],['en-US','invalid','ja']]){
  const c=await browser.newContext({locale:browserLocale});
  await c.route('**/*',r=>r.request().url().startsWith(url+'/')?r.continue():(external.push(r.request().url()),r.abort()));
  const p=await c.newPage();p.on('pageerror',e=>errors.push(e.message));await p.addInitScript(mock);await p.addInitScript(v=>localStorage.setItem('atlas.language.v1',v),stored);await p.goto(url);await p.waitForFunction(v=>document.documentElement.lang===v,expected);await c.close();
 }
 assert.deepEqual(external,[]);assert.deepEqual(errors,[]);
 console.log('PASS i18n: '+keys.length+' keys per language, '+checks+' language/view/width/theme checks, immediate switch / persisted / system fallback, unchanged raw history/filters/profile, dynamic keys/parts, localized import error and details; 0 external requests / 0 page errors.');
}finally{await browser.close();}
