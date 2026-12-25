// Anonymous fixture for 0.4 restored listening detail, yearly review and technical chart UX.
import {strict as assert} from 'node:assert';
import {createRequire} from 'node:module';
import {mkdir} from 'node:fs/promises';
const {chromium}=createRequire(import.meta.url)('playwright');
const url=process.env.ATLAS_UI_URL||'http://127.0.0.1:1436';
assert.match(url,/^http:\/\/127\.0\.0\.1:\d+$/);
const out='.qa/ui-review';await mkdir(out,{recursive:true});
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
        if(view==='habits')return {range:{from:opts.from??'2025-01-01',to:opts.to??'2025-12-31'},coverage:{from:'2024-01-01',to:'2026-12-31'},stats:{...stats,uniqueTracks:2,uniqueArtists:2,uniqueAlbums:2,calendarDays:365,coveredDays:365}};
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
const browser=await chromium.launch({channel:'msedge',headless:true}),errors=[],external=[];
try{
 const ctx=await browser.newContext({viewport:{width:1440,height:900},locale:'ja-JP'});
 await ctx.route('**/*',r=>r.request().url().startsWith(url+'/')?r.continue():(external.push(r.request().url()),r.abort()));
 const page=await ctx.newPage();page.on('pageerror',e=>errors.push(e.message));await page.addInitScript(mock);await page.goto(url);
 const head=name=>page.getByRole('heading',{name,exact:true});
 const nav=async name=>{await page.getByRole('navigation').getByRole('button',{name,exact:true}).click();await page.getByRole('heading',{name,level:1,exact:true}).waitFor();await page.locator('.results-section,.review-toolbar').first().waitFor();};
 const dialog=page.getByRole('dialog',{name:'曲詳細'});
 await head('月別の再生時間').waitFor();await page.getByText('再生時間 1位の曲',{exact:true}).waitFor();
 await page.getByRole('button',{name:'画像設定',exact:true}).waitFor();await page.locator('#profile-select').selectOption('p1');await page.getByRole('button',{name:'画像設定',exact:true}).waitFor();assert.equal(await page.getByText('設定確認中',{exact:false}).count(),0);await page.screenshot({path:out+'/overview-1440-light.png',fullPage:true});
 await page.getByRole('button',{name:'聴取詳細へ',exact:true}).first().click();await dialog.waitFor();
 await dialog.getByText('Spotifyの同一IDで集計',{exact:true}).waitFor();
 await dialog.getByRole('button',{name:'元の画面へ',exact:true}).click();await dialog.waitFor({state:'hidden'});
 await nav('再生履歴');
 const search=page.getByLabel('このデータを検索');await search.fill('同名合成曲');
 await page.waitForFunction(()=>window.__reviewCalls.some(c=>c.cmd==='query'&&c.args.view==='history'&&c.args.opts.q==='同名合成曲'));
 await page.locator('#date-from').fill('2025-12-01');await page.locator('#date-to').fill('2025-12-31');
 await page.waitForFunction(()=>window.__reviewCalls.some(c=>c.cmd==='query'&&c.args.view==='history'&&c.args.opts.to==='2025-12-31'));
 await page.getByRole('button',{name:'上部 次のページ',exact:true}).click();
 await page.waitForFunction(()=>window.__reviewCalls.some(c=>c.cmd==='query'&&c.args.view==='history'&&c.args.opts.offset===40));
 const detailButton=page.getByRole('button',{name:'同名合成曲 の聴取詳細を開く',exact:true}).last();await detailButton.scrollIntoViewIfNeeded();
 const scroll=await page.evaluate(()=>window.scrollY);await detailButton.click();
 await dialog.waitFor();await dialog.getByText('選択した再生の詳細',{exact:true}).waitFor();
 await dialog.getByText('長期履歴',{exact:true}).waitFor();await dialog.locator('.technical-plot svg').first().waitFor();await dialog.getByText('Spotifyの同一IDで集計',{exact:true}).waitFor();
 assert.ok(await page.evaluate(()=>window.__reviewCalls.some(c=>c.cmd==='query'&&c.args.view==='track_detail'&&c.args.opts.eventId&&c.args.opts.from==='2025-12-01')));
 await page.screenshot({path:out+'/track-detail-1440-light.png'});
 await dialog.getByRole('button',{name:'次へ',exact:true}).click();await dialog.getByText(/31–/).waitFor();
 await dialog.getByRole('button',{name:'この再生',exact:true}).first().click();
 await page.getByRole('dialog',{name:'再生記録の詳細'}).waitFor();
 await page.getByRole('button',{name:'前の詳細へ',exact:true}).click();await dialog.getByText(/31–/).waitFor();
 await page.keyboard.press('Escape');await dialog.waitFor({state:'hidden'});
 assert.equal(await search.inputValue(),'同名合成曲');assert.equal(await page.locator('#date-from').inputValue(),'2025-12-01');
 assert.ok(Math.abs((await page.evaluate(()=>window.scrollY))-scroll)<8,'outer scroll should be restored');
 assert.ok(await detailButton.evaluate(el=>document.activeElement===el));
 await nav('ランキング');await page.getByRole('button',{name:'同名合成曲 の聴取詳細を開く',exact:true}).first().click();
 await dialog.waitFor();await dialog.getByRole('button',{name:'Spotifyで開く',exact:false}).first().click();
 assert.ok(await page.evaluate(()=>window.__reviewCalls.some(c=>c.cmd==='open_entity'&&c.args.uri==='spotify:track:'+'Z'.repeat(21)+'1')));
 await dialog.getByRole('button',{name:'アーティストの詳細',exact:true}).click();await page.getByRole('dialog',{name:'アーティスト詳細'}).waitFor();await page.getByRole('button',{name:'元の画面へ',exact:true}).click();
 await nav('年ごとの振り返り');await head('2026年').waitFor();
 await page.getByText('公式合成曲 A',{exact:true}).waitFor();for(const [button,id] of [['公式Wrapped','review-official-heading'],['本人補足','review-personal-heading'],['履歴集計','review-local-heading']]){await page.locator('.review-shortcuts').getByRole('button',{name:new RegExp(button)}).focus();await page.keyboard.press('Enter');assert.equal(await page.evaluate(()=>document.activeElement.id),id);}await page.getByText('履歴からの独自集計',{exact:false}).first().waitFor();
 assert.equal(await page.getByText('2,026年',{exact:true}).count(),0);
 await page.getByRole('button',{name:'名称不明の曲',exact:true}).waitFor();await page.getByRole('button',{name:'名称不明の曲',exact:true}).click();await dialog.waitFor();await page.waitForFunction(()=>window.__reviewCalls.some(c=>c.cmd==='query'&&c.args.view==='track_detail'&&c.args.opts.uri==='spotify:track:'+'Z'.repeat(21)+'2'&&c.args.opts.from==='2026-01-01'));await page.keyboard.press('Escape');await dialog.waitFor({state:'hidden'});await page.getByText('公式 2位',{exact:true}).waitFor();await page.getByText('名称が提供されていない公式ジャンル順位・概念ID',{exact:true}).click();
 await page.getByText('spotify:genre:concept-anonymous-a',{exact:true}).waitFor();
 await page.getByRole('button',{name:'この順位を本人補足',exact:true}).first().click();
 await page.getByLabel('名称',{exact:true}).fill('本人確認の合成ジャンル');
 await page.getByRole('button',{name:'本人補足を保存',exact:true}).click();
 await page.getByText('本人確認の合成ジャンル',{exact:true}).first().waitFor();
 await page.getByText('公式の数値・順位をそのまま表示します。独自集計や本人補足とは区別しています。',{exact:true}).waitFor();
 await page.getByRole('button',{name:'前年',exact:true}).click();await head('2025年').waitFor();
 // Save completion after switching years must not pull the UI back to stale year.
 await page.getByRole('button',{name:'補足を追加',exact:true}).click();
 await page.getByLabel('名称',{exact:true}).fill('遅延合成補足');
 await page.evaluate(()=>window.__noteDelay=600);
 await page.getByRole('button',{name:'本人補足を保存',exact:true}).click();
 await page.getByRole('button',{name:'翌年',exact:true}).click();await head('2026年').waitFor();
 await page.waitForTimeout(700);await head('2026年').waitFor();assert.equal(await page.getByText('遅延合成補足',{exact:true}).count(),0);
 await page.getByRole('button',{name:'ダーク',exact:true}).click();await page.evaluate(()=>window.scrollTo(0,0));
 await page.screenshot({path:out+'/year-review-1440-dark.png',fullPage:true});
 await page.getByText('元の公式サマリー明細（確認用）',{exact:true}).click();
 await page.getByText('同名合成曲',{exact:true}).first().waitFor();
 await page.getByRole('button',{name:'公式Wrappedを追加・更新',exact:true}).click();
 await page.getByText('公式Wrappedを更新しました。',{exact:true}).waitFor();
 await nav('技術データ');await head('選択ビットレートの構成').waitFor(); await page.locator('.technical-plot svg').first().waitFor();assert.ok(await page.locator('.technical-plot svg path').count()>3);
 await page.getByLabel('グラフの選択点',{exact:true}).selectOption('2025-02');
 await page.getByText('この区分は未観測です。',{exact:true}).waitFor();
 await page.getByLabel('グラフの選択点',{exact:true}).selectOption('2025-01');
 await page.getByText('6 / 10 件',{exact:false}).first().waitFor();
 await page.getByText('グラフの数値・観測母数',{exact:true}).click();await page.getByText('合成安全イベント',{exact:true}).first().waitFor();
 await page.getByRole('button',{name:'2図を比較',exact:true}).click();await head('希望と選択の比較').waitFor();
 await page.getByRole('button',{name:'1図表示に戻す',exact:true}).click();
 await page.setViewportSize({width:1440,height:1050});await page.locator('.tech-chart-card').first().scrollIntoViewIfNeeded();await page.getByLabel('グラフの選択点',{exact:true}).selectOption('2025-01');await page.locator('.tech-chart-card').first().screenshot({path:out+'/technical-chart-1440-dark.png'});await page.evaluate(()=>window.scrollTo(0,0));await page.setViewportSize({width:1440,height:1850});await page.screenshot({path:out+'/technical-1440-dark.png'});await page.setViewportSize({width:1440,height:900});
 await page.getByRole('button',{name:'同じ技術ZIPで指標を更新',exact:true}).click();
 await page.getByText('技術指標の限定更新が完了しました。',{exact:true}).waitFor();
 assert.ok(await page.evaluate(()=>window.__reviewCalls.some(c=>c.cmd==='pick_and_refresh_technical')));
 for(const width of [1440,1100,850,635,375]){
   await page.setViewportSize({width,height:900});
   for(const theme of ['ライト','ダーク']){
     await page.getByRole('button',{name:theme,exact:true}).click();
     for(const name of ['概要','再生履歴','年ごとの振り返り','技術データ']){
       await nav(name);if(name==='年ごとの振り返り')await head('2026年').waitFor();if(name==='技術データ')await head('選択ビットレートの構成').waitFor();
       const dims=await page.evaluate(()=>({s:document.documentElement.scrollWidth,w:innerWidth}));assert.ok(dims.s<=dims.w+1,width+' '+theme+' '+name);
       if(name==='再生履歴'){await page.getByRole('button',{name:'同名合成曲 の聴取詳細を開く',exact:true}).first().click();await dialog.waitFor();const rect=await dialog.boundingBox();assert.ok(rect.x>=0&&rect.x+rect.width<=width);await page.keyboard.press('Escape');await dialog.waitFor({state:'hidden'});}
       if(width===375||width===1100)await page.screenshot({path:out+'/'+width+'-'+theme+'-'+name+'.png',fullPage:true});
     }
   }
 }
 // Studio opened from local detail restores the ranking and selected year.
 await page.setViewportSize({width:1440,height:900});
 await nav('ランキング');await page.getByLabel('このデータを検索').fill('合成');
 await page.locator('#date-from').fill('2025-12-01');await page.locator('#date-to').fill('2025-12-31');
 await page.waitForFunction(()=>window.__reviewCalls.some(c=>c.cmd==='query'&&c.args.view==='rankings'&&c.args.opts.q==='合成'&&c.args.opts.to==='2025-12-31'));
 await page.locator('.detail-launch').first().click();await dialog.waitFor();
 await dialog.getByRole('button',{name:'この期間のカードを作る',exact:true}).click();await page.locator('.studio-root').waitFor();
 await page.locator('.studio-return').click();await dialog.waitFor();await page.keyboard.press('Escape');await dialog.waitFor({state:'hidden'});
 assert.equal(await page.locator('#search').inputValue(),'合成');assert.equal(await page.locator('#date-from').inputValue(),'2025-12-01');assert.equal(await page.locator('#date-to').inputValue(),'2025-12-31');
 await nav('年ごとの振り返り');await page.getByLabel('年（JST）').selectOption('2025');await head('2025年').waitFor();
 await page.getByRole('button',{name:'この期間のカードを作る',exact:true}).first().click();await page.locator('.studio-root').waitFor();
 await page.locator('.studio-return').click();await head('2025年').waitFor();
 assert.equal(await page.getByLabel('年（JST）').inputValue(),'2025');
 assert.deepEqual(errors,[]);assert.deepEqual(external,[]);
 console.log('PASS 0.4: overview leaders, detail event/URI/scroll/focus/nested page, year/official/unknown ID/notes/race, limited refresh, technical composition/missing/compare, 40 width/theme checks; zero external browser requests or page errors.');
 await ctx.close();
}finally{await browser.close();}
