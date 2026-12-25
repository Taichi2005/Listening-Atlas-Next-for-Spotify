// 0.3.0 timeline, native-date alternatives and technical charts. All fixtures invented.
import {strict as assert} from 'node:assert';
import {createRequire} from 'node:module';
import {mkdir} from 'node:fs/promises';
const {chromium}=createRequire(import.meta.url)('playwright');
const url=process.env.ATLAS_UI_URL||'http://127.0.0.1:1435';
assert.match(url,/^http:\/\/127\.0\.0\.1:\d+$/);
const out='.qa/ui-timeline';await mkdir(out,{recursive:true});

function mock(){
  const DAY=86400000,epoch=d=>Date.parse(d+'T00:00:00Z'),day=n=>new Date(n).toISOString().slice(0,10);
  const base={from:'2023-01-01',to:'2025-12-31'};
  const events=[];
  for(let y=2023;y<=2025;y++)for(let m=1;m<=12;m++){
    if(y===2024&&[2,3].includes(m))continue;
    const date=y+'-'+String(m).padStart(2,'0');
    events.push({at:date+'-01',ms:1200000+(m*371931+y*199)%4200000});
    events.push({at:date+'-15',ms:m%5===0?null:60000*m});
  }
  events.push({at:'2024-02-28',ms:60000},{at:'2024-02-29',ms:300000},{at:'2024-03-01',ms:240000},{at:'2024-03-02',ms:0},{at:'2024-03-03',ms:null});
  const track='spotify:track:'+'Z'.repeat(21)+'1',track2='spotify:track:'+'Z'.repeat(21)+'2';
  const songs=[{title:'同名合成曲',artist:'匿名 A',album:'匿名盤 A',uri:track,rank:1,ms:60000},{title:'同名合成曲',artist:'匿名 B',album:'匿名盤 B',uri:track2,rank:2,ms:300000},{title:'識別子なし',artist:'匿名 C',album:'匿名盤 C',uri:null,rank:3,ms:0}];
  window.__timelineCalls=[];window.__delayRange='';window.__delayMs=0;window.__techDelay=0;
  const max=(a,b)=>a>b?a:b,min=(a,b)=>a<b?a:b;
  function rowsFor(range,grain){
    let cursor=epoch(range.from);const end=epoch(range.to),rows=[];
    while(cursor<=end){
      const d=new Date(cursor),from=day(cursor);
      const key=grain==='month'?from.slice(0,7):grain==='week'?day(cursor-((d.getUTCDay()+6)%7)*DAY):from;
      const bucketEnd=grain==='month'?Date.UTC(d.getUTCFullYear(),d.getUTCMonth()+1,1)-DAY:grain==='week'?epoch(key)+6*DAY:cursor;
      const to=day(Math.min(end,bucketEnd));
      const ev=events.filter(e=>e.at>=from&&e.at<=to);
      const known=ev.filter(e=>e.ms!==null),missing=ev.length-known.length,ms=known.length?known.reduce((sum,e)=>sum+e.ms,0):null;
      rows.push({key,from,to,ms,events:ev.length,plays:known.filter(e=>e.ms>0).length,zero:known.filter(e=>e.ms===0).length,missing,status:ev.length===0?'empty':known.length===0?'unknown':missing?'partial':'known',partialCoverage:false});
      cursor=epoch(to)+DAY;
    }
    return rows;
  }
  function timeline(opts){
    const domain={from:max(opts.from||base.from,base.from),to:min(opts.to||base.to,base.to)};
    if(domain.from>domain.to)return {view:'timeline',domain:null,range:null,coverage:null,grain:'month',rail:[],rows:[],summary:[],columns:[],note:'合成データなし'};
    let range={from:max(opts.rangeFrom||domain.from,domain.from),to:min(opts.rangeTo||domain.to,domain.to)};
    if(opts.month){const [y,m]=opts.month.split('-').map(Number);range={from:max(range.from,opts.month+'-01'),to:min(range.to,day(Date.UTC(y,m,0)))};}
    const days=(epoch(range.to)-epoch(range.from))/DAY+1,grain=opts.month?'day':opts.grain==='auto'?(days<=62?'day':days<=126?'week':'month'):opts.grain||'month';
    const rows=rowsFor(range,grain),rail=rowsFor(domain,'month'),ms=rows.reduce((s,r)=>s+(r.ms??0),0);
    return {view:'timeline',domain,range,coverage:base,grain,rail,rows,columns:[],summary:[{label:'再生時間',value:ms,unit:'ms'},{label:'再生回数',value:rows.reduce((s,r)=>s+r.plays,0),unit:'回'},{label:'履歴',value:rows.reduce((s,r)=>s+r.events,0),unit:'件'}],note:'匿名合成データ。時間不明と記録なしを区別しています。'};
  }
  function charts(opts){
    const line=(id,title,unit,series)=>({id,title,kind:'line',unit,note:'元イベントに基づく観測値。表のページと独立。',series,range:{from:'2025-01-01',to:opts.grain==='day'?'2025-01-04':opts.grain==='week'?'2025-01-26':'2025-03-31',totalPeriods:3,shownPeriods:3},observedRange:{observedFrom:'2025-01-02',observedTo:opts.grain==='day'?'2025-01-04':opts.grain==='week'?'2025-01-20':'2025-03-15'},truncated:false});
    const bar=(id,title,unit,series)=>({...line(id,title,unit,series),kind:'bar',range:null});
    const labels=opts.grain==='day'?['2025-01-02','2025-01-03','2025-01-04']:opts.grain==='week'?['2025-01-06','2025-01-13','2025-01-20']:['2025-01','2025-02','2025-03'];
    const series=(key,label,values)=>({key,label,points:values.map((v,i)=>({label:labels[i],value:v,observed:v===null?0:5,eligible:v===null?0:7,missing:v===null?0:2,min:v,max:v,source:'匿名観測イベント'}))});
    if(opts.section==='quality')return [line('latency','転送時間の推移','ms',[series('cdn','CDN',[15,null,27]),series('resolve','名前解決',[5,8,null])]),line('errors','再生エラー・途切れの推移','件',[series('errors','エラー',[0,1,null]),series('stutter','途切れ',[2,0,3])])];
    if(opts.section==='series')return [line('bitrate','選択ファイルと目標ビットレート','bps',[series('bitrate','選択ファイル',[240000,null,320000]),series('target','目標',[160000,180000,280000])])];
    return [bar('routes','観測区分の内訳','件',[series('routes','観測件数',[12,0,4])]),bar('transfer','取得量の内訳','MiB',[series('transfer','取得量',[1.5,null,2.5])])];
  }
  window.__TAURI_INTERNALS__={invoke:async(cmd,args={})=>{
    window.__timelineCalls.push({cmd,args});const {view,opts={}}=args;
    switch(cmd){
      case 'profiles':return [{id:'anon',name:'合成プロファイル'}];
      case 'online_artwork_enabled':return false;
      case 'online_artwork_pause':case 'online_artwork_resume':case 'cancel_online_artwork':return null;
      case 'artwork_lookup':return {items:args.keys.map(key=>({key,source:null,data:null}))};
      case 'query':{
        if(view==='habits')return {range:{from:opts.from??base.from,to:opts.to??base.to},coverage:base,stats:{events:4,plays:3,plays30:2,ms:360000,days:2,zero:0,missing:1,uniqueTracks:2,uniqueArtists:2,uniqueAlbums:2,source:'extended',calendarDays:30,coveredDays:30}};
        if(view==='year_review'){const y=opts.year??2025;return {view:'year_review',years:[2025,2024],selectedYear:y,official:{available:true,stats:[{key:'ms',label:'公式再生時間',value:1800000,unit:'ms'}],ranks:{tracks:[],artists:[],albums:[],genres:[]},identity:[]},personal:[],local:{source:'extended',stats:[{key:'ms',label:'再生時間',value:1800000,unit:'ms'}],tracks:[],artists:[],albums:[],months:[],titles:[],coverageNote:'匿名合成'} };}
        if(view==='coverage')return opts.scope==='technical'?{from:'2025-01-01',to:'2025-03-31'}:base;
        if(view==='timeline'){
          if(opts.rangeFrom&&opts.rangeFrom===window.__delayRange)await new Promise(r=>setTimeout(r,window.__delayMs));
          return timeline(opts);
        }
        if(view==='technical'){
          if(opts.offset)await new Promise(r=>setTimeout(r,window.__techDelay));
          const rows=Array.from({length:45},(_,i)=>({metric:'匿名指標 '+(i+1),period:'2025-01-'+String(i%28+1).padStart(2,'0'),mean:i,observed:5,eligible:7,missing:2,unit:'bps'}));
          const columns=[{key:'metric',label:'指標'},{key:'period',label:'期間'},{key:'mean',label:'値'},{key:'observed',label:'観測数'},{key:'eligible',label:'対象数'},{key:'missing',label:'欠測'}];
          return {view,rows:rows.slice(opts.offset||0,(opts.offset||0)+(opts.limit||40)),total:rows.length,offset:opts.offset||0,limit:opts.limit||40,summary:[{label:'観測',value:45,unit:'件'}],columns,charts:charts(opts),note:'匿名技術記録。音質の保証ではありません。'};
        }
        let rows=songs,columns=[{key:'title',label:'曲名'},{key:'artist',label:'名義'},{key:'ms',label:'再生時間',format:'duration'}];
        if(view==='history'&&opts.uri)rows=rows.filter(r=>r.uri===opts.uri);
        if(opts.q)rows=rows.filter(r=>r.title.includes(opts.q));
        if(view==='discovery')rows=rows.map(r=>({...r,source:'匿名データ',reason:'架空の根拠'}));
        return {view,rows:rows.slice(opts.offset||0,(opts.offset||0)+(opts.limit||40)),columns,summary:[],total:rows.length,offset:opts.offset||0,limit:opts.limit||40,note:'匿名データ'};
      }
      default:throw new Error('Unexpected mock '+cmd);
    }
  }};
}

const browser=await chromium.launch({channel:'msedge',headless:true});
const errors=[],outside=[];
try{
  const ctx=await browser.newContext({viewport:{width:1440,height:920},locale:'ja-JP'});
  await ctx.route('**/*',r=>r.request().url().startsWith(url+'/')?r.continue():(outside.push(r.request().url()),r.abort()));
  const page=await ctx.newPage();
  page.on('pageerror',e=>errors.push(e.message));await page.addInitScript(mock);
  await page.goto(url);
  const heading=name=>page.getByRole('heading',{name,exact:true});
  const selected=()=>page.locator('.timeline-summary-head strong').innerText();
  const getCalls=()=>page.evaluate(()=>window.__timelineCalls.filter(c=>c.cmd==='query'&&c.args.view==='timeline').map(c=>c.args.opts));
  const nav=async name=>{await page.getByRole('navigation').getByRole('button',{name,exact:true}).click();await page.getByRole('heading',{name,level:1,exact:true}).waitFor();await page.locator('.results-section').waitFor();};
  const waitRange=async(from,to)=>{await page.waitForFunction(([f,e])=>document.querySelector('.timeline-summary-head strong')?.textContent?.includes(f+' ～ '+e+'（JST）'),[from,to]);};
  async function setRange(from,to,grain='auto'){
    await page.locator('#tl-start').fill(from);await page.locator('#tl-end').fill(to);
    await page.locator('#tl-grain').selectOption(grain);await page.getByRole('button',{name:'範囲を表示',exact:true}).click();
  }
  await heading('月別の再生時間').waitFor();await waitRange('2023-01-01','2025-12-31');
  await page.screenshot({path:out+'/overview-month-1440-light.png',fullPage:true});
  // Native pointer drag the right handle of the ECharts range slider.
  const rail=page.locator('.rail-chart');await rail.scrollIntoViewIfNeeded();
  let rect=await rail.boundingBox();assert.ok(rect);
  const startX=rect.x+rect.width-10,y=rect.y+rect.height-18;
  const targetX=rect.x+10+(rect.width-20)*100/1096;
  const before=(await getCalls()).length;
  const initialRailBars=await rail.locator('svg path[fill="#167a61"]').count();assert.ok(initialRailBars>12);
  await page.mouse.move(startX,y);await page.mouse.down();await page.mouse.move(targetX,y,{steps:16});await page.mouse.up();
  await heading('週別の再生時間').waitFor();
  let last=(await getCalls()).at(-1);
  assert.equal(last.grain,'auto');assert.ok(last.rangeFrom&&last.rangeTo);
  assert.ok((Date.parse(last.rangeTo)-Date.parse(last.rangeFrom))/86400000+1<=126);
  assert.ok((await getCalls()).length<=before+2,'pointer drag should not flood IPC');
  const weekly=await selected();
  await rail.scrollIntoViewIfNeeded();rect=await rail.boundingBox();
  const endX=rect.x+10+(rect.width-20)*((Date.parse(last.rangeTo)-Date.parse('2023-01-01'))/86400000+1)/1096;
  const dailyX=rect.x+10+(rect.width-20)*40/1096;
  await page.mouse.move(endX,rect.y+rect.height-18);await page.mouse.down();await page.mouse.move(dailyX,rect.y+rect.height-18,{steps:10});await page.mouse.up();
  await heading('日別の再生時間').waitFor();
  const daily=await selected();assert.notEqual(daily,weekly);
  // Full-domain bars remain visible when a narrow period is selected; zooming only moves the control axis.
  const railBars=await rail.locator('svg path[fill="#167a61"]').count();assert.equal(railBars,initialRailBars,'full-domain rail must retain all monthly bars');
  await page.getByRole('button',{name:'ダーク',exact:true}).click();assert.equal(await selected(),daily);
  await page.setViewportSize({width:850,height:920});assert.equal(await selected(),daily);
  await page.setViewportSize({width:1440,height:920});
  await page.getByRole('button',{name:'前の範囲へ',exact:true}).click();
  await heading('週別の再生時間').waitFor();assert.equal(await selected(),weekly);
  await page.getByRole('button',{name:'全域に戻す',exact:true}).click();await waitRange('2023-01-01','2025-12-31');
  // Ctrl+wheel zoom is confined to the rail, not the normal window scroll.
  await rail.scrollIntoViewIfNeeded();rect=await rail.boundingBox();const beforeWheel=await selected();
  await page.mouse.move(rect.x+rect.width/2,rect.y+16);await page.keyboard.down('Control');
  try{await page.mouse.wheel(0,-520);}finally{await page.keyboard.up('Control');}
  await page.waitForFunction(previous=>document.querySelector('.timeline-summary-head strong')?.textContent!==previous,beforeWheel);
  await page.getByRole('button',{name:'全域に戻す',exact:true}).click();await waitRange('2023-01-01','2025-12-31');
  // Native dates and explicit grain: select a 3-month range, click actual February bar.
  await setRange('2024-01-01','2024-03-31','month');
  await waitRange('2024-01-01','2024-03-31');await heading('月別の再生時間').waitFor();
  const label=page.locator('.timeline-plot svg text').filter({hasText:/^2024-02$/}).first();
  await label.scrollIntoViewIfNeeded();const labelBox=await label.boundingBox();assert.ok(labelBox);
  const bar=await page.locator('.timeline-plot svg path').evaluateAll((paths,x)=>{
    const candidates=paths.map(p=>({fill:p.getAttribute('fill'),b:p.getBoundingClientRect()})).filter(p=>p.fill&&p.fill!=='none'&&p.b.width>3&&p.b.height>1&&p.b.width<80&&Math.abs(p.b.x+p.b.width/2-x)<10);
    return candidates.length?{x:candidates[0].b.x+candidates[0].b.width/2,y:candidates[0].b.y+candidates[0].b.height/2}:null;
  },labelBox.x+labelBox.width/2);
  assert.ok(bar,'February bar should have an actual clickable SVG geometry');
  await page.mouse.click(bar.x,bar.y);
  await heading('日別の再生時間').waitFor();await waitRange('2024-02-01','2024-02-29');
  assert.equal((await getCalls()).at(-1).month,'2024-02');
  await page.locator('.timeline-table tr').filter({hasText:'2024-02-28'}).getByText('60,000 ms',{exact:true}).waitFor();
  await page.locator('.timeline-table tr').filter({hasText:'2024-02-29'}).getByText('300,000 ms',{exact:true}).waitFor();
  assert.equal(await page.locator('.timeline-table tbody tr').count(),29);
  assert.equal(await page.locator('.timeline-table tbody tr').filter({hasText:'2024-03-01'}).count(),0);
  await page.evaluate(()=>{document.activeElement?.blur();window.scrollTo(0,0);});await page.screenshot({path:out+'/overview-daily-feb-1440-dark.png',fullPage:true});
  // Back keeps exact previous range; keyboard-select drill and partial month are the same scope.
  await page.getByRole('button',{name:'前の範囲へ',exact:true}).click();await waitRange('2024-01-01','2024-03-31');
  await page.locator('#tl-drill').selectOption('2024-02');await page.getByRole('button',{name:'日別へ',exact:true}).click();await waitRange('2024-02-01','2024-02-29');
  await setRange('2024-02-28','2024-03-02','month');await waitRange('2024-02-28','2024-03-02');
  await page.getByRole('button',{name:'2024-02 を日別へ',exact:true}).click();await waitRange('2024-02-28','2024-02-29');
  assert.equal(await page.locator('.timeline-table tbody tr').count(),2);
  // A delayed earlier query cannot overwrite a later date-range request.
  await page.evaluate(()=>{window.__delayRange='2024-01-01';window.__delayMs=480;});
  await setRange('2024-01-01','2024-01-31','auto');await setRange('2024-03-01','2024-03-31','auto');
  await waitRange('2024-03-01','2024-03-31');await page.waitForTimeout(600);assert.match(await selected(),/2024-03-01.*2024-03-31/);
  await page.locator('.timeline-table tr').filter({hasText:'2024-03-02'}).getByText('0msの記録あり',{exact:true}).waitFor();
  await page.locator('.timeline-table tr').filter({hasText:'2024-03-03'}).getByText('時間不明',{exact:true}).waitFor();
  // Coverage-based preset with old archival data, not today's date; technical periods independent.
  await page.getByRole('button',{name:'末尾30日',exact:true}).click();await waitRange('2025-12-02','2025-12-31');await heading('日別の再生時間').waitFor();
  await nav('技術データ');assert.equal(await page.locator('#date-from').inputValue(),'');
  await page.getByRole('button',{name:'末尾90日',exact:true}).click();
  await page.waitForFunction(()=>window.__timelineCalls.some(c=>c.cmd==='query'&&c.args.view==='technical'&&c.args.opts.to==='2025-03-31'));
  await page.getByRole('button',{name:'時間推移',exact:true}).click();await page.locator('#tech-grain').selectOption('day');
  await page.getByRole('heading',{name:'選択ファイルと目標ビットレート',exact:true}).waitFor();
  await page.waitForFunction(()=>window.__timelineCalls.some(c=>c.cmd==='query'&&c.args.view==='technical'&&c.args.opts.grain==='day'));
  await page.locator('.tech-chart-card').first().getByText('グラフの数値・観測母数',{exact:true}).click();
  await page.getByText('匿名観測イベント',{exact:true}).first().waitFor();
  const oldChart=await page.locator('.tech-chart-card').first().elementHandle();
  await page.evaluate(()=>window.__techDelay=350);
  await page.getByRole('button',{name:'次へ',exact:true}).click();
  await page.getByText(/明細ページを更新中/).waitFor();
  assert.ok(await oldChart.evaluate(el=>el.isConnected),'technical chart must remain in DOM during paging');
  await page.getByText('41–45 / 45 件',{exact:true}).first().waitFor();
  await page.getByRole('button',{name:'遅延・エラー',exact:true}).click();
  await page.getByRole('heading',{name:'転送時間の推移',exact:true}).waitFor();
  await page.getByRole('button',{name:'2図を比較',exact:true}).click();await page.getByRole('heading',{name:'再生エラー・途切れの推移',exact:true}).waitFor();
  await page.locator('#tech-grain').selectOption('month');
  await page.waitForFunction(()=>window.__timelineCalls.some(c=>c.cmd==='query'&&c.args.view==='technical'&&c.args.opts.section==='quality'&&c.args.opts.grain==='month'));
  await page.getByRole('heading',{name:'転送時間の推移',exact:true}).waitFor();
  await page.evaluate(()=>window.scrollTo(0,0));await page.setViewportSize({width:1440,height:1380});await page.screenshot({path:out+'/technical-quality-1440-dark.png'});
  await page.locator('.tech-chart-card').first().getByText('グラフの数値・観測母数',{exact:true}).click();await page.evaluate(()=>{document.activeElement?.blur();window.scrollTo(0,0);});await page.setViewportSize({width:1440,height:1640});await page.screenshot({path:out+'/technical-quality-values-1440-dark.png'});await page.setViewportSize({width:1440,height:920});
  for(const tab of ['回線','出力経路','デバイス','指標']){await page.getByRole('button',{name:tab,exact:true}).click();await page.locator('.tech-chart-card').first().waitFor();}
  await nav('概要');await waitRange('2025-12-02','2025-12-31');
  // Exact URI history jump avoids same-name mix and can return to original filters.
  await nav('ランキング');
  await page.getByRole('button',{name:'同名合成曲 の履歴で絞る',exact:true}).first().click();
  await heading('再生履歴').waitFor();await page.getByText(/同名合成曲（曲ID完全一致）/).waitFor();
  await page.waitForFunction(()=>window.__timelineCalls.some(c=>c.cmd==='query'&&c.args.view==='history'&&c.args.opts.uri==='spotify:track:'+'Z'.repeat(21)+'1'));
  await page.getByText('1–1 / 1 件',{exact:true}).first().waitFor();
  await page.getByRole('button',{name:'元の画面・条件へ',exact:true}).click();
  await heading('ランキング').waitFor();assert.equal(await page.locator('#date-to').inputValue(),'2025-12-31');
  await page.getByRole('button',{name:'履歴で検索',exact:true}).click();
  await heading('再生履歴').waitFor();await page.getByText(/名称検索・同名別曲を含む/).waitFor();
  await page.getByRole('button',{name:'絞り込み解除',exact:true}).click();
  assert.equal(await page.getByText(/名称検索・同名別曲を含む/).count(),0);
  // Five widths × both themes for overview and technical charts.
  for(const width of [1440,1100,850,635,375]){
    await page.setViewportSize({width,height:920});
    for(const theme of ['ライト','ダーク']){
      await page.getByRole('button',{name:theme,exact:true}).click();
      await nav('概要');await heading('月別の再生時間').waitFor();
      let dims=await page.evaluate(()=>({scroll:document.documentElement.scrollWidth,view:innerWidth}));assert.ok(dims.scroll<=dims.view+1,'overview overflow '+width+' '+theme);
      await page.screenshot({path:out+'/overview-'+width+'-'+(theme==='ライト'?'light':'dark')+'.png',fullPage:true});
      await nav('技術データ');await page.getByRole('button',{name:'遅延・エラー',exact:true}).click();await page.locator('.tech-chart-card').first().waitFor();
      dims=await page.evaluate(()=>({scroll:document.documentElement.scrollWidth,view:innerWidth}));assert.ok(dims.scroll<=dims.view+1,'technical overflow '+width+' '+theme);
      await page.screenshot({path:out+'/technical-'+width+'-'+(theme==='ライト'?'light':'dark')+'.png',fullPage:true});
    }
  }
  await page.setViewportSize({width:1440,height:920});await nav('概要');await page.getByRole('button',{name:'全期間',exact:true}).first().click();
  await waitRange('2023-01-01','2025-12-31');
  await setRange('2024-02-01','2024-03-31','month');await waitRange('2024-02-01','2024-03-31');
  await setRange('2024-02-01','2024-02-29','day');await waitRange('2024-02-01','2024-02-29');
  await page.getByRole('button',{name:'この期間のカードを作る',exact:true}).click();await page.locator('.studio-root').waitFor();
  await page.locator('.studio-return').click();await waitRange('2024-02-01','2024-02-29');
  assert.equal(await page.locator('.timeline-table tbody tr').count(),29);
  await page.getByRole('button',{name:'前の範囲へ',exact:true}).click();await waitRange('2024-02-01','2024-03-31');
  assert.deepEqual(errors,[]);assert.deepEqual(outside,[]);
  console.log('PASS timeline: real slider pointer drag month→week→day, canonical dates/resizing/themes, actual bar drill + keyboard alternative, leap Feb totals, partial month, race, last recorded coverage, independent technical charts/paging, URI history return and 20 viewport/theme checks; no external browser requests or page errors.');
  await ctx.close();
}finally{await browser.close();}
