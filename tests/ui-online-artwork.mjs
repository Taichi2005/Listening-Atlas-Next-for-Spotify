// Synthetic browser test: abstract PNG patterns, never actual album art or personal records.
import {strict as assert} from 'node:assert';
import {createRequire} from 'node:module';
import {mkdir} from 'node:fs/promises';
import {deflateSync} from 'node:zlib';
const {chromium}=createRequire(import.meta.url)('playwright');
const url=process.env.ATLAS_UI_URL||'http://127.0.0.1:1433';
assert.match(url,/^http:\/\/127\.0\.0\.1:\d+$/);
const out='.qa/ui-online-artwork';
await mkdir(out,{recursive:true});
// Simple geometric vector-like design drawn into PNG pixels, no photos or protected materials.
function cover(seed){
  const w=120,h=seed===1?90:120, bytes=Buffer.alloc((w*3+1)*h);
  const palettes=[[[29,73,82],[98,200,172],[227,240,219]],[[60,47,88],[231,154,106],[249,226,183]],[[33,48,75],[125,154,222],[230,229,244]],[[41,76,52],[188,215,110],[246,243,197]]];
  const colors=palettes[seed%palettes.length];
  for(let y=0;y<h;y++)for(let x=0;x<w;x++){
    const p=(Math.abs(x-w/2)+Math.abs(y-h/2)<24)?2:((x*1.7+y+seed*20)%54<19)?1:0;
    const i=y*(w*3+1)+1+x*3;bytes.set(colors[p],i);
  }
  const crc=b=>{let n=0xffffffff;for(const v of b){n^=v;for(let i=0;i<8;i++)n=(n>>>1)^((n&1)?0xedb88320:0);}return (n^0xffffffff)>>>0;};
  const chunk=(tag,data)=>{const t=Buffer.from(tag),head=Buffer.alloc(4),tail=Buffer.alloc(4);head.writeUInt32BE(data.length);tail.writeUInt32BE(crc(Buffer.concat([t,data])));return Buffer.concat([head,t,data,tail]);};
  const ihdr=Buffer.alloc(13);ihdr.writeUInt32BE(w,0);ihdr.writeUInt32BE(h,4);ihdr[8]=8;ihdr[9]=2;
  return 'data:image/png;base64,'+Buffer.concat([Buffer.from([137,80,78,71,13,10,26,10]),chunk('IHDR',ihdr),chunk('IDAT',deflateSync(bytes)),chunk('IEND',Buffer.alloc(0))]).toString('base64');
}
const covers=[0,1,2,3].map(cover);
function mock(pictures){
  const profiles=[{id:'p1',name:'匿名プロファイル A'},{id:'p2',name:'匿名プロファイル B'}];
  const enabled={p1:false,p2:false};
  const artist='合成名義';
  const fakeMbid='00000000-0000-4000-8000-000000000001';
  const track=i=>'spotify:track:'+String(i+1).padStart(22,'Z');
  const albumNames=['合成盤 01','合成盤 01','複数候補盤','未発見盤','通信障害盤','名義なし盤','不正応答盤','合成盤 02','合成盤 03','合成盤 04','合成盤 05','合成盤 06'];
  const rows=albumNames.map((album,i)=>({rank:i+1,title:'匿名曲 '+String(i+1).padStart(2,'0'),artist:i===5?null:artist,album,uri:track(i),artworkKey:i===5?{track:track(i)}:{track:track(i),album,artist}}));
  const manual={p1:{[track(0)]:pictures[0]},p2:{}};
  window.__onlineCalls=[];window.__onlineDelay=100;window.__recover=false;
  const keyFor=k=>k.track||JSON.stringify([k.album,k.artist]);
  const cols=[{key:'rank',label:'順位'},{key:'title',label:'曲名'},{key:'artist',label:'名義'},{key:'album',label:'アルバム'}];
  window.__TAURI_INTERNALS__={invoke:async(cmd,args={})=>{
    window.__onlineCalls.push({cmd,args});
    const {id,enabled:value,keys,key,view,opts={}}=args;
    switch(cmd){
      case 'profiles':return profiles;
      case 'online_artwork_enabled':return enabled[id];
      case 'online_artwork_pause':case 'online_artwork_resume':return null;
      case 'set_online_artwork':enabled[id]=value;return null;
      case 'cancel_online_artwork':return null;
      case 'artwork_lookup':return {items:keys.map(k=>{const data=manual[id][keyFor(k)]||manual[id][keyFor({album:k.album,artist:k.artist})];return {key:k,source:data?(manual[id][keyFor(k)]?'track':'album'):null,data:data||null};})};
      case 'remove_artwork':delete manual[id][keyFor(key)];return null;
      case 'pick_artwork':manual[id][keyFor(key)]=pictures[2];return {source:key.track?'track':'album',data:pictures[2]};
      case 'online_artwork_lookup':{
        if(!enabled[id])throw new Error('Online request without confirmation');
        if(keys.length>2||keys.some(k=>!k.artist||!k.album||k.track))throw new Error('Out-of-scope online request');
        // Deliberately return a late answer even if the caller cancelled.
        await new Promise(r=>setTimeout(r,window.__onlineDelay));
        return {pause:null,items:keys.map(k=>{
          let status=k.album==='複数候補盤'?'ambiguous':k.album==='未発見盤'?'missing':k.album==='通信障害盤'&&!window.__recover?'error':'found';
          const malformed=k.album==='不正応答盤';
          return {key:{album:k.album,artist:k.artist},source:status==='found'?'online':null,
            data:status==='found'?(malformed?'https://invalid.example/not-an-image.png':pictures[id==='p1'?1:3]):null,
            mbid:status==='found'?fakeMbid:null,status};
        })};
      }
      case 'open_artwork_source':if(args.mbid!==fakeMbid)throw new Error('Invalid source');return null;
      case 'open_track':return null;
      case 'query':{
        if(view==='year_review'){const y=opts.year??2025;return {view:'year_review',years:[2025,2024],selectedYear:y,official:{available:true,stats:[{key:'ms',label:'公式再生時間',value:1800000,unit:'ms'}],ranks:{tracks:[],artists:[],albums:[],genres:[]},identity:[]},personal:[],local:{source:'extended',stats:[{key:'ms',label:'再生時間',value:1800000,unit:'ms'}],tracks:[],artists:[],albums:[],months:[],titles:[],coverageNote:'匿名合成'} };}
        if(view==='coverage')return {from:'2025-01-01',to:'2025-12-31'};
        if(view==='timeline'){

          const domain={from:'2025-01-01',to:'2025-12-31'};
          const rail=Array.from({length:12},(_,i)=>{const key='2025-'+String(i+1).padStart(2,'0');const to=new Date(Date.UTC(2025,i+1,0)).toISOString().slice(0,10);return {key,from:key+'-01',to,ms:i===3?null:2400000+(i*456789)%5100000,plays:39+i*15,events:40+i*16,zero:0,missing:i===3?1:0,status:i===3?'unknown':'known'};});
          return {view:'timeline',domain,coverage:domain,range:domain,grain:'month',rail,rows:rail,summary:[{label:'再生時間',value:126540000,unit:'ms'},{label:'再生回数',value:2468,unit:'回'},{label:'再生した日',value:127,unit:'日'}],columns:[],note:'合成データのみ。欠測値はゼロと区別しています。'};
        }
        let output=rows,columns=cols;
        if(view==='overview'){output=[{month:'2025-01',ms:3600000}];columns=[{key:'month',label:'月'},{key:'ms',label:'再生時間',format:'duration'}];}
        if(view==='playlists'&&opts.listId===undefined){output=[{title:'合成リスト',items:12,listId:1}];columns=[{key:'title',label:'リスト名'},{key:'items',label:'曲数'}];}
        if(view==='discovery')output=rows.map(r=>({...r,source:'匿名保存',score:3,reason:'合成データ内の候補',marked:false}));
        if(view==='rankings'&&opts.group==='album')output=rows.map(r=>({...r,title:r.album,artworkKey:r.artist?{album:r.album,artist:r.artist}:null}));
        return {view,rows:output.slice(opts.offset||0,(opts.offset||0)+(opts.limit||40)),columns,summary:[{label:'対象記録',value:12,unit:'件'}],total:output.length,offset:opts.offset||0,limit:opts.limit||40,years:[2025],note:'自作幾何学画像と架空データによる匿名テスト。外部APIは未接続。'};
      }
      default:throw new Error('Unexpected mock call '+cmd);
    }
  }};
}
const browser=await chromium.launch({channel:'msedge',headless:true});
const errors=[],outside=[];
try{
  const ctx=await browser.newContext({viewport:{width:1440,height:900},locale:'ja-JP'});
  await ctx.route('**/*',r=>r.request().url().startsWith(url+'/')?r.continue():(outside.push(r.request().url()),r.abort()));
  const page=await ctx.newPage();
  page.on('pageerror',e=>errors.push(e.message));
  await page.addInitScript(mock,covers);
  await page.goto(url);
  const ensureConsent=async()=>{const entry=page.getByRole('button',{name:'画像設定',exact:true});if(await entry.isVisible().catch(()=>false))await entry.click();};
  const buttonOn=()=>page.getByRole('button',{name:'オンラインのジャケット画像を表示',exact:true});
  const buttonOff=()=>page.getByRole('button',{name:'オフにする',exact:true});
  const nav=async name=>{await page.getByRole('navigation').getByRole('button',{name,exact:true}).click();await page.getByRole('heading',{name,level:1,exact:true}).waitFor();await page.locator('.results-section').waitFor();if(name==='年ごとの振り返り'){const raw=page.locator('details.review-raw');if(!(await raw.evaluate(e=>e.open)))await raw.locator('summary').click();}};
  const thumb=(title,label)=>page.locator('button.art-thumb[aria-label="'+title+' の画像の詳細（'+label+'）"]');
  await nav('ランキング');
  await ensureConsent();await buttonOn().waitFor();
  await thumb('匿名曲 01','曲個別の画像').waitFor();
  assert.equal(await page.evaluate(()=>window.__onlineCalls.filter(c=>c.cmd==='online_artwork_lookup').length),0);
  await page.screenshot({path:out+'/permission-off-light.png',fullPage:false});
  await buttonOn().focus();await buttonOn().press('Enter');
  await buttonOff().waitFor();await page.getByText('1–8 / 12 件',{exact:true}).first().waitFor();
  await thumb('匿名曲 02','オンライン代表ジャケット').waitFor();
  await thumb('匿名曲 03','候補が複数／照合保留').waitFor();
  await thumb('匿名曲 04','画像未発見').waitFor();
  await thumb('匿名曲 05','取得失敗').waitFor();
  await thumb('匿名曲 06','名義・盤名が不明').waitFor();
  await thumb('匿名曲 07','取得失敗').waitFor();
  await thumb('匿名曲 08','オンライン代表ジャケット').waitFor();
  assert.equal(await thumb('匿名曲 01','曲個別の画像').locator('img').getAttribute('src'),covers[0]);
  const calls=await page.evaluate(()=>window.__onlineCalls.filter(c=>c.cmd==='online_artwork_lookup').flatMap(c=>c.args.keys));
  assert.equal(calls.filter(k=>k.album==='合成盤 01').length,1);
  assert.ok(calls.every(k=>!k.track&&k.album&&k.artist));
  assert.ok(calls.length<=8);
  assert.ok(await page.evaluate(()=>window.__onlineCalls.every(c=>c.cmd!=='online_artwork_lookup'||c.args.keys.length<=2)));
  await page.screenshot({path:out+'/ranking-online-light.png',fullPage:true});
  // Source is a separate explicit action. The image/detail click does not open external pages.
  assert.equal(await page.evaluate(()=>window.__onlineCalls.filter(c=>c.cmd==='open_artwork_source').length),0);
  const link=page.getByRole('button',{name:'匿名曲 02 の MusicBrainz / Cover Art Archive 出典を開く',exact:true});
  await link.click();
  assert.equal(await page.evaluate(()=>window.__onlineCalls.filter(c=>c.cmd==='open_artwork_source').length),1);
  const second=thumb('匿名曲 02','オンライン代表ジャケット');
  await second.focus();await second.press('Enter');
  const dialog=page.getByRole('dialog',{name:'画像の詳細'});
  await dialog.waitFor();
  await dialog.getByRole('heading',{name:'代表ジャケット'}).waitFor();
  assert.equal(await dialog.locator('details[open]').count(),0);
  await page.screenshot({path:out+'/source-dialog-light.png'});
  await page.keyboard.press('Escape');await dialog.waitFor({state:'hidden'});
  assert.ok(await second.evaluate(el=>document.activeElement===el));
  // Selecting an override is optional, buried in details; deleting it restores automatic image.
  await second.click();await dialog.getByText('補助設定 · 手動画像を管理',{exact:true}).click();
  await dialog.getByRole('button',{name:'画像を選ぶ'}).click();
  await thumb('匿名曲 02','曲個別の画像').waitFor();
  await dialog.getByRole('button',{name:'画像を解除'}).click();
  await thumb('匿名曲 02','オンライン代表ジャケット').waitFor();
  await dialog.getByRole('button',{name:'画像の詳細を閉じる'}).click();
  // Retry explicitly; ambiguous and invalid URL remain undisplayed.
  await page.evaluate(()=>window.__recover=true);
  await page.getByRole('button',{name:'再試行',exact:true}).click();
  await thumb('匿名曲 05','オンライン代表ジャケット').waitFor();
  // Only next visible page is requested. Race on disable must discard its late response.
  await page.evaluate(()=>window.__onlineDelay=700);
  await page.getByRole('button',{name:'次へ',exact:true}).click();
  await page.getByText('9–12 / 12 件',{exact:true}).first().waitFor();
  await page.waitForFunction(()=>window.__onlineCalls.some(c=>c.cmd==='online_artwork_lookup'&&c.args.keys.some(k=>k.album==='合成盤 03')));
  await buttonOff().click();
  await ensureConsent();await buttonOn().waitFor();
  await page.waitForTimeout(900);
  assert.equal(await page.getByRole('button',{name:/オンライン代表ジャケット/}).count(),0);
  assert.ok(await page.evaluate(()=>window.__onlineCalls.some(c=>c.cmd==='cancel_online_artwork'&&c.args.id==='p1')));
  // Re-enable, switch to profile B before A's request returns; B remains opt-out.
  await ensureConsent();await buttonOn().click();
  await page.waitForFunction(()=>window.__onlineCalls.filter(c=>c.cmd==='online_artwork_lookup'&&c.args.id==='p1').length>4);
  await page.getByLabel('プロファイル',{exact:true}).selectOption('p2');
  await ensureConsent();await buttonOn().waitFor();await page.waitForTimeout(900);
  assert.equal(await page.getByRole('button',{name:/オンライン代表ジャケット/}).count(),0);
  assert.equal(await page.evaluate(()=>window.__onlineCalls.filter(c=>c.cmd==='online_artwork_lookup'&&c.args.id==='p2').length),0);
  await page.evaluate(()=>window.__onlineDelay=60);
  await ensureConsent();await buttonOn().click();
  await thumb('匿名曲 02','オンライン代表ジャケット').waitFor();
  assert.equal(await thumb('匿名曲 02','オンライン代表ジャケット').locator('img').getAttribute('src'),covers[3]);
  // Returning to previously opted-in A uses its own local/online images, not B's.
  await page.getByLabel('プロファイル',{exact:true}).selectOption('p1');
  await thumb('匿名曲 01','曲個別の画像').waitFor();
  await thumb('匿名曲 02','オンライン代表ジャケット').waitFor();
  assert.equal(await thumb('匿名曲 02','オンライン代表ジャケット').locator('img').getAttribute('src'),covers[1]);
  const widths=[1440,1100,850,635,375],names=['ランキング','再生履歴','ライブラリ','プレイリスト','年ごとの振り返り','発掘'];
  for(const width of widths){
    await page.setViewportSize({width,height:900});
    for(const theme of ['ライト','ダーク']){
      await page.getByRole('button',{name:theme,exact:true}).click();
      for(const name of names){
        await nav(name);
        if(name==='プレイリスト')await page.getByRole('button',{name:'明細',exact:true}).click();
        await thumb('匿名曲 02','オンライン代表ジャケット').waitFor();
        const dims=await page.evaluate(()=>({scroll:document.documentElement.scrollWidth,view:innerWidth}));
        assert.ok(dims.scroll<=dims.view+1,name+' '+theme+' '+width+' overflow');
        if(name==='発掘')await page.screenshot({path:out+'/discovery-'+width+'-'+(theme==='ライト'?'light':'dark')+'.png'});
      }
      await nav('ランキング');await page.getByRole('button',{name:'アルバム',exact:true}).click();
      await page.locator('button.art-thumb img').first().waitFor();
      await page.getByRole('button',{name:'曲',exact:true}).click();
      await thumb('匿名曲 02','オンライン代表ジャケット').waitFor();
    }
  }
  await nav('発掘');await thumb('匿名曲 02','オンライン代表ジャケット').click();
  await dialog.waitFor();const box=await dialog.boundingBox();assert.ok(box.x>=0&&box.x+box.width<=375);
  await page.screenshot({path:out+'/source-dialog-375-dark.png'});
  await page.keyboard.press('Escape');await dialog.waitFor({state:'hidden'});
  await buttonOff().click();await ensureConsent();await buttonOn().waitFor();
  assert.deepEqual(errors,[]);assert.deepEqual(outside,[]);
  console.log('PASS online artwork: opt-in + revoke, no network without consent, page bound 8 + batch bound 2, dedup, progress/missing/ambiguous/error/unsafe URL rejection, manual override, source click, race cancel, profile isolation, keyboard, 7 modes × 5 widths × 2 themes. Zero external browser requests and page errors.');
  await ctx.close();
}finally{await browser.close();}
