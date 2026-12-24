// Browser-only UI verification. These are invented, non-user fixture records.
// No native ZIP, Spotify account, external connection, or real playback is accessed.
import { strict as assert } from 'node:assert';
import { createRequire } from 'node:module';
import { mkdir } from 'node:fs/promises';
const { chromium } = createRequire(import.meta.url)('playwright');
const url = process.env.ATLAS_UI_URL || 'http://127.0.0.1:1431';
assert.match(url, /^http:\/\/127\.0\.0\.1:\d+$/);
const out = '.qa/ui-smoke';
await mkdir(out, { recursive:true });

function installMock(initialEmpty) {
  let profileList = initialEmpty ? [] : [{id:'fixture',name:'匿名テスト'}];
  let imported = !initialEmpty;
  let cancelled = false, statusCount=0, marked=false;
  window.__atlasCalls = [];
  const uri='spotify:track:ZZZZZZZZZZZZZZZZZZZZZ1';
  const track={title:'合成トラック A',artist:'匿名アーティスト A',album:'合成アルバム A',uri};
  const c=(key,label,format)=>({key,label,...(format?{format}:{})});
  window.__TAURI_INTERNALS__ = { invoke:async (cmd,payload={})=>{
    window.__atlasCalls.push({cmd,payload});
    switch(cmd){
      case 'profiles':return profileList;
      case 'online_artwork_enabled':return false;
      case 'online_artwork_pause':case 'online_artwork_resume':return null;
      case 'cancel_online_artwork':return null;
      case 'create_profile':{const p={id:'fixture-new',name:payload.name};profileList=[...profileList,p];return p;}
      case 'pick_and_import':cancelled=false;statusCount=0;return 'fixture-job';
      case 'job_status':{
        statusCount++;
        if(cancelled)return {id:'fixture-job',phase:'cancelled',done:2,total:10,label:'取り消し済み'};
        if(statusCount>8){imported=true;return {id:'fixture-job',phase:'done',done:10,total:10,label:'完了'};}
        return {id:'fixture-job',phase:'running',done:statusCount,total:10,label:'合成ZIPを検証中'};
      }
      case 'cancel_job':cancelled=true;return null;
      case 'mark':marked=payload.value;return null;
      case 'open_track':return null;
      case 'query':{
        const {view,opts}=payload;
        if(view==='year_review'){const y=opts.year??2025;return {view:'year_review',years:[2025,2024],selectedYear:y,official:{available:true,stats:[{key:'ms',label:'公式再生時間',value:1800000,unit:'ms'}],ranks:{tracks:[],artists:[],albums:[],genres:[]},identity:[]},personal:[],local:{source:'extended',stats:[{key:'ms',label:'再生時間',value:1800000,unit:'ms'}],tracks:[],artists:[],albums:[],months:[],titles:[],coverageNote:'匿名合成'} };}
        if(view==='coverage')return imported?{from:'2025-01-01',to:'2025-12-31'}:{from:null,to:null};
        if(view==='timeline'){
          if(!imported)return {view:'timeline',domain:null,coverage:null,range:null,grain:'month',rail:[],rows:[],summary:[],columns:[],note:'合成データのみ'};
          const domain={from:'2025-01-01',to:'2025-12-31'};
          const rail=Array.from({length:12},(_,i)=>{const key='2025-'+String(i+1).padStart(2,'0');const to=new Date(Date.UTC(2025,i+1,0)).toISOString().slice(0,10);return {key,from:key+'-01',to,ms:i===3?null:2400000+(i*456789)%5100000,plays:39+i*15,events:40+i*16,zero:0,missing:i===3?1:0,status:i===3?'unknown':'known'};});
          return {view:'timeline',domain,coverage:domain,range:domain,grain:'month',rail,rows:rail,summary:[{label:'再生時間',value:126540000,unit:'ms'},{label:'再生回数',value:2468,unit:'回'},{label:'再生した日',value:127,unit:'日'}],columns:[],note:'合成データのみ。欠測値はゼロと区別しています。'};
        }
        const summary=[{label:'再生時間',value:126540000,unit:'ms'},{label:'再生回数',value:2468,unit:'回'},{label:'再生した日',value:127,unit:'日'}];
        let rows=[],columns=[],note='合成データのみ。欠測値はゼロとは区別しています。',extra={};
        const basic=[c('title','曲名'),c('artist','アーティスト'),c('album','アルバム')];
        if(view==='overview'){
          columns=[c('month','月'),c('events','履歴記録'),c('plays','再生数'),c('ms','再生時間','duration'),c('missing','欠測')];
          rows=Array.from({length:12},(_,i)=>({month:'2025-'+String(i+1).padStart(2,'0'),events:40+i*16,plays:39+i*15,ms:i===3?null:2400000+(i*456789)%5100000,missing:i===3?1:0}));
        }else if(view==='rankings'){
          columns=[c('rank','順位'),...basic,c('plays','再生回数'),c('ms','再生時間','duration'),c('revisits','再訪日数')];
          rows=Array.from({length:55},(_,i)=>({...track,title:'合成トラック '+String(i+1).padStart(2,'0'),rank:i+1,plays:100-i,ms:10000000-i*101337,revisits:54-i,uri:i===1?null:uri}));
        }else if(view==='history'){
          columns=[c('at','再生日時 (JST)'),...basic,c('media','種別'),c('ms','再生時間','duration'),c('skipped','スキップ','boolean')];
          rows=[{...track,at:'2025-12-20 12:34:56',media:'music',ms:180000,skipped:0},{...track,title:'リンク不明の合成曲',uri:null,at:'2025-12-19 12:00:00',media:'music',ms:null,skipped:1}];
        }else if(view==='library'){
          columns=[c('kind','種別'),...basic];rows=[{...track,kind:'music'},{...track,title:'リンク不明の合成曲',uri:null,kind:'music'}];
        }else if(view==='playlists'){
          if(opts.listId!==undefined){columns=basic;rows=[track];}
          else {columns=[c('title','一覧名'),c('items','曲数'),c('dated','日付あり')];rows=[{title:'プレイリスト 1',items:12,dated:11,listId:1}];}
        }else if(view==='wrapped'){
          columns=[c('year','年度'),c('metricLabel','指標'),c('rank','順位'),c('name','名前'),c('valueText','値'),c('evidence','根拠')];
          rows=[{year:2025,metricLabel:'トップ曲',rank:1,name:track.title,valueText:'12回',uri,evidence:'匿名サマリー'}];extra.years=[2025,2024];
        }else if(view==='technical'){
          if(opts.section==='series'){
            columns=[c('month','月'),c('metric','指標'),c('mean','平均'),c('observed','観測数'),c('eligible','母数'),c('unit','単位')];
            rows=[{month:'2025-01',metric:'合成指標',mean:320000,observed:12,eligible:15,unit:'bps'},{month:'2025-03',metric:'合成指標',mean:opts.metric==='wifi_bps'?null:192000,observed:7,eligible:12,unit:'bps'}];
          }else{columns=[c('metric','指標'),c('mean','平均'),c('observed','観測数'),c('eligible','母数'),c('unit','単位')];rows=[{metric:'合成指標',mean:320000,observed:12,eligible:15,unit:'bps'}];}
        }else if(view==='discovery'){
          columns=[...basic,c('source','出所'),c('reason','根拠'),c('score','点数')];
          rows=[{...track,title:opts.section==='unlabelled'?null:'合成候補 A',source:'ライブラリ',reason:'合成データに記録されている候補です。',score:3,marked},{...track,title:'合成候補 B',source:'プレイリスト',reason:'合成データのみ。',score:2,marked}];
        }
        if(view==='technical'){extra.charts=[{id:'fixture-tech',title:'合成技術指標',kind:'line',unit:'bps',note:'合成の技術観測',series:[{key:'mean',label:'平均',points:rows.map(r=>({label:r.month??r.metric??'観測',value:r.mean??null,observed:r.observed??0,eligible:r.eligible??0,missing:0}))}],truncated:false}];}
        if(opts.q){rows=rows.filter(r=>JSON.stringify(r).includes(opts.q));}
        if(!imported)rows=[];
        return {view,columns,rows:rows.slice(opts.offset||0,(opts.offset||0)+(opts.limit||40)),summary:imported?summary:[],total:rows.length,offset:opts.offset||0,limit:opts.limit||40,note,...extra};
      }
      default:throw new Error('Unexpected IPC: '+cmd);
    }
  }};
}

const browser=await chromium.launch({channel:'msedge',headless:true});
const errors=[],external=[];
async function pageFor(empty=false){
  const context=await browser.newContext({viewport:{width:1440,height:900},locale:'ja-JP'});
  await context.route('**/*',r=>{
    if(r.request().url().startsWith(url+'/'))return r.continue();
    external.push(r.request().url());return r.abort();
  });
  const page=await context.newPage();
  page.on('pageerror',e=>errors.push(e.message));
  await page.addInitScript(installMock,empty);
  await page.goto(url);
  return {page,context};
}
async function waitResults(page){
  await page.locator('.results-section,.empty').first().waitFor({state:'visible'});
}
async function nav(page,name){
  await page.getByRole('navigation').getByRole('button',{name,exact:true}).click();
  await page.getByRole('heading',{name,level:1,exact:true}).waitFor();
  await waitResults(page);
}
async function noOverflow(page,label){
  const dimensions=await page.evaluate(()=>({scroll:document.documentElement.scrollWidth,view:innerWidth}));
  assert.ok(dimensions.scroll<=dimensions.view+1,label+' overflow '+JSON.stringify(dimensions));
}
try {
  const {page,context}=await pageFor();
  await waitResults(page);
  const names=['概要','ランキング','再生履歴','ライブラリ','プレイリスト','年ごとの振り返り','発掘','技術データ'];
  const widths=[1440,1100,850,635,375];
  for(const width of widths){
    await page.setViewportSize({width,height:900});
    for(const theme of ['ライト','ダーク']){
      await page.getByRole('button',{name:theme,exact:true}).click();
      for(let i=0;i<names.length;i++){
        await nav(page,names[i]);await noOverflow(page,width+' '+theme+' '+names[i]);
        if(i===0||width===1100||width===375)await page.screenshot({path:out+'/'+width+'-'+(theme==='ライト'?'light':'dark')+'-'+i+'.png',fullPage:true});
      }
    }
  }
  await page.setViewportSize({width:1100,height:800});
  await nav(page,'ランキング');
  await page.getByRole('button',{name:'次へ',exact:true}).click();
  await page.getByText('41–55 / 55 件',{exact:true}).first().waitFor();
  await page.getByRole('button',{name:'前へ',exact:true}).click();
  await page.getByText('1–40 / 55 件',{exact:true}).first().waitFor();
  await page.getByLabel('種別',{exact:true}).selectOption('music');
  await page.waitForFunction(()=>window.__atlasCalls.some(c=>c.cmd==='query'&&c.payload.view==='rankings'&&c.payload.opts.media==='music'));
  await page.getByRole('button',{name:'30日',exact:true}).click();
  await page.waitForFunction(()=>window.__atlasCalls.some(c=>c.cmd==='query'&&c.payload.opts.from&&c.payload.opts.to));
  await waitResults(page);
  await page.getByRole('button',{name:'履歴で検索',exact:true}).first().click();
  await page.getByRole('heading',{name:'再生履歴',level:1,exact:true}).waitFor();
  await nav(page,'ライブラリ');await page.getByRole('button',{name:'合成トラック A のSpotify Webページを開く'}).click();
  assert.ok(await page.evaluate(()=>window.__atlasCalls.some(c=>c.cmd==='open_track'&&/^Z{21}1$/.test(c.payload.id))));
  await nav(page,'プレイリスト');await page.getByRole('button',{name:'明細',exact:true}).click();
  await page.getByText('プレイリスト 1',{exact:true}).waitFor();
  await page.getByRole('button',{name:'一覧に戻る'}).click();
  await nav(page,'年ごとの振り返り');await page.getByLabel('年（JST）').selectOption('2024');
  await page.waitForFunction(()=>window.__atlasCalls.some(c=>c.cmd==='query'&&c.payload.view==='year_review'&&c.payload.opts.year===2024));
  await nav(page,'技術データ');await page.getByRole('button',{name:'時間推移'}).click();
  await page.locator('.technical-plot').waitFor();
  await page.getByLabel('指標',{exact:true}).selectOption('wifi_bps');
  await page.waitForFunction(()=>window.__atlasCalls.some(c=>c.cmd==='query'&&c.payload.opts.metric==='wifi_bps'));
  await page.getByRole('button',{name:'回線',exact:true}).click();await waitResults(page);
  await page.getByRole('button',{name:'出力経路',exact:true}).click();await waitResults(page);
  await page.getByRole('button',{name:'デバイス',exact:true}).click();await waitResults(page);
  await nav(page,'発掘');await page.getByRole('button',{name:'印を付ける'}).first().click();
  await page.getByRole('button',{name:'印あり'}).first().waitFor();
  for(const tab of ['曲名なし','再発掘','照合保留','評価の目安','未記録候補']){await page.getByRole('button',{name:tab,exact:true}).click();await waitResults(page);}
  await context.close();
  const missing=await pageFor(true);
  await missing.page.getByRole('heading',{name:/聴いた音楽を、\s*自分の地図に。/}).waitFor();
  await missing.page.screenshot({path:out+'/empty-profile.png',fullPage:true});
  await missing.page.getByRole('button',{name:'プロファイルを作成',exact:true}).click();
  await missing.page.getByLabel('プロファイル名',{exact:true}).fill('匿名追加');
  await missing.page.getByRole('button',{name:'作成',exact:true}).click();
  await missing.page.getByRole('heading',{name:'該当する記録はありません'}).waitFor();
  await missing.page.screenshot({path:out+'/empty-records.png',fullPage:true});
  await missing.page.getByRole('button',{name:'ZIPを取り込む',exact:true}).first().click();
  await missing.page.locator('progress').waitFor();
  await missing.page.screenshot({path:out+'/job-running.png',fullPage:true});
  await missing.page.getByRole('button',{name:'取り消す',exact:true}).click();
  await missing.page.getByText('取り込みを取り消しました。既存データは変更されていません。',{exact:true}).waitFor();
  await missing.page.getByRole('button',{name:'ZIPを取り込む',exact:true}).first().click();
  await missing.page.getByText('取り込みが完了しました。集計を更新しました。',{exact:true}).waitFor({timeout:10000});
  await missing.page.locator('.results-section').waitFor();
  await missing.context.close();
  assert.deepEqual(errors,[]);
  assert.deepEqual(external,[]);
  console.log('PASS: 8 views × 5 widths × 2 themes (80 checks), paging, media, period, link, local search, playlist, Wrapped, technical, marking, profile creation, import cancel/complete. No page errors or external requests.');
} finally {await browser.close();}
