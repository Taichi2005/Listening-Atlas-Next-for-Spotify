// Synthetic browser test: abstract PNG patterns, never actual album art or personal records.
import {strict as assert} from 'node:assert';
import {createRequire} from 'node:module';
import {mkdir} from 'node:fs/promises';
import {deflateSync} from 'node:zlib';
const {chromium}=createRequire(import.meta.url)('playwright');
const url=process.env.ATLAS_UI_URL||'http://127.0.0.1:1434';
assert.match(url,/^http:\/\/127\.0\.0\.1:\d+$/);
const out='.qa/ui-artwork-pause';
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
  const profiles=[{id:'p1',name:'匿名プロファイル A'},{id:'p2',name:'匿名プロファイル B'}],enabled={p1:false,p2:false};
  const track=i=>'spotify:track:'+String(i+1).padStart(22,'Z');
  const rows=Array.from({length:12},(_,i)=>({rank:i+1,title:'匿名曲 '+String(i+1).padStart(2,'0'),artist:'合成名義',album:'合成盤 '+String(i+1).padStart(2,'0'),uri:track(i),artworkKey:{track:track(i),album:'合成盤 '+String(i+1).padStart(2,'0'),artist:'合成名義'}}));
  const manual={p1:{[track(8)]:pictures[0]},p2:{}},cache={p1:new Map(),p2:new Map()};
  const mbid='00000000-0000-4000-8000-000000000002';
  const token=k=>JSON.stringify([k.album,k.artist]);
  const deferred=key=>({key,source:null,data:null,mbid:null,status:'deferred'});
  const fail=key=>({key,source:null,data:null,mbid:null,status:'error'});
  const success=(id,key)=>({key,source:'online',data:pictures[id==='p1'?1:3],mbid,status:'found'});
  let pause=null;
  window.__pauseCalls=[];window.__attempts=[];window.__mode='503';window.__duration=2600;
  const pauseFor=(kind,status,zone='unknown',provider='musicbrainz')=>({provider,kind,httpStatus:status,zone,retryAt:Date.now()+window.__duration});
  const columns=[{key:'rank',label:'順位'},{key:'title',label:'曲名'},{key:'artist',label:'名義'},{key:'album',label:'アルバム'}];
  window.__TAURI_INTERNALS__={invoke:async(cmd,args={})=>{
    window.__pauseCalls.push({cmd,args});
    const {id,enabled:value,keys,view,opts={}}=args;
    switch(cmd){
      case 'profiles':return profiles;
      case 'online_artwork_enabled':return enabled[id];
      case 'set_online_artwork':enabled[id]=value;if(!value)cache[id].clear();return null;
      case 'online_artwork_pause':return pause;
      case 'online_artwork_resume':if(pause&&Date.now()<pause.retryAt)return pause;pause=null;return null;
      case 'cancel_online_artwork':return null;
      case 'artwork_lookup':return {items:keys.map(key=>({key,source:manual[id][key.track]?'track':null,data:manual[id][key.track]||null}))};
      case 'online_artwork_cached':
        if(keys.length>8||!enabled[id])throw new Error('Unexpected cache lookup');
        return {items:keys.map(k=>cache[id].get(token(k))??deferred(k)),pause};
      case 'online_artwork_lookup':{
        if(!enabled[id]||keys.length>2||keys.some(k=>!k.album||!k.artist||k.track))throw new Error('Unexpected lookup');
        if(pause)throw new Error('LIVE LOOKUP DURING PAUSE');
        let output=[];
        for(const key of keys){
          const present=cache[id].get(token(key));
          if(present){output.push(present);continue;}
          if(pause){output.push(deferred(key));continue;}
          if(window.__mode!=='state_error')window.__attempts.push({id,key,mode:window.__mode});
          if(window.__mode==='503'){pause=pauseFor('rate_limited',503,'global');output.push(fail(key));}
          else if(window.__mode==='success-429'){
            const item=success(id,key);cache[id].set(token(key),item);output.push(item);window.__mode='429';
          }else if(window.__mode==='429'){pause=pauseFor('rate_limited',429,'ip');output.push(fail(key));}
          else if(window.__mode==='timeout'){pause=pauseFor('timeout',null,'unknown','coverart');output.push(fail(key));}
          else if(window.__mode==='state_error'){pause=pauseFor('state_error',null);output.push(deferred(key));}
          else if(window.__mode==='missing'){const item={key,source:null,data:null,mbid:null,status:'missing'};cache[id].set(token(key),item);output.push(item);window.__mode='ambiguous';}
          else if(window.__mode==='ambiguous'){const item={key,source:null,data:null,mbid:null,status:'ambiguous'};cache[id].set(token(key),item);output.push(item);window.__mode='success';}
          else {const item=success(id,key);cache[id].set(token(key),item);output.push(item);}
        }
        return {items:output,pause};
      }
      case 'open_artwork_source':if(args.mbid!==mbid)throw new Error('Invalid source');return null;
      case 'query':{
        if(view==='year_review'){const y=opts.year??2025;return {view:'year_review',years:[2025,2024],selectedYear:y,official:{available:true,stats:[{key:'ms',label:'公式再生時間',value:1800000,unit:'ms'}],ranks:{tracks:[],artists:[],albums:[],genres:[]},identity:[]},personal:[],local:{source:'extended',stats:[{key:'ms',label:'再生時間',value:1800000,unit:'ms'}],tracks:[],artists:[],albums:[],months:[],titles:[],coverageNote:'匿名合成'} };}
        if(view==='coverage')return {from:'2025-01-01',to:'2025-12-31'};
        if(view==='timeline'){

          const domain={from:'2025-01-01',to:'2025-12-31'};
          const rail=Array.from({length:12},(_,i)=>{const key='2025-'+String(i+1).padStart(2,'0');const to=new Date(Date.UTC(2025,i+1,0)).toISOString().slice(0,10);return {key,from:key+'-01',to,ms:i===3?null:2400000+(i*456789)%5100000,plays:39+i*15,events:40+i*16,zero:0,missing:i===3?1:0,status:i===3?'unknown':'known'};});
          return {view:'timeline',domain,coverage:domain,range:domain,grain:'month',rail,rows:rail,summary:[{label:'再生時間',value:126540000,unit:'ms'},{label:'再生回数',value:2468,unit:'回'},{label:'再生した日',value:127,unit:'日'}],columns:[],note:'合成データのみ。欠測値はゼロと区別しています。'};
        }
        let resultRows=rows,cols=columns;
        if(view==='overview'||view==='technical'){resultRows=[{month:'2025-01',ms:3600000}];cols=[{key:'month',label:'月'},{key:'ms',label:'再生時間',format:'duration'}];}
        if(view==='discovery'){
          // Show both a manual image and a previously successful online image in the same screen.
          resultRows=[rows[8],...rows.slice(0,8),...rows.slice(9)].map(r=>({...r,source:'匿名保存',score:3,reason:'合成データのみ',marked:false}));
        }
        if(opts.q)resultRows=resultRows.filter(r=>r.title?.includes(opts.q));
        return {view,rows:resultRows.slice(opts.offset||0,(opts.offset||0)+(opts.limit||40)),columns:cols,summary:[{label:'対象記録',value:resultRows.length,unit:'件'}],total:resultRows.length,offset:opts.offset||0,limit:opts.limit||40,summaryLabel:'匿名',note:'匿名合成データ・自作幾何学画像。外部API未接続。'};
      }
      default:throw new Error('Unexpected mock call '+cmd);
    }
  }};
}
const browser=await chromium.launch({channel:'msedge',headless:true}),errors=[],outside=[];
try{
  const ctx=await browser.newContext({viewport:{width:1100,height:900},locale:'ja-JP'});
  await ctx.route('**/*',r=>r.request().url().startsWith(url+'/')?r.continue():(outside.push(r.request().url()),r.abort()));
  const page=await ctx.newPage();
  page.on('pageerror',e=>errors.push(e.message));
  await page.addInitScript(mock,covers);
  await page.goto(url);
  const nav=async name=>{await page.getByRole('navigation').getByRole('button',{name,exact:true}).click();await page.getByRole('heading',{name,level:1,exact:true}).waitFor();await page.locator('.results-section').waitFor();};
  const ensureConsent=async()=>{const entry=page.getByRole('button',{name:'画像設定',exact:true});if(await entry.isVisible().catch(()=>false))await entry.click();};
  const buttonOn=()=>page.getByRole('button',{name:'オンラインのジャケット画像を表示',exact:true});
  const buttonOff=()=>page.getByRole('button',{name:'オフにする',exact:true});
  const retry=()=>page.getByRole('button',{name:'再試行',exact:true});
  const thumb=(title,label)=>page.locator('button.art-thumb[aria-label="'+title+' の画像の詳細（'+label+'）"]');
  const counts=()=>page.locator('.art-network-status');
  const attempts=()=>page.evaluate(()=>window.__attempts.length);
  const waitForCount=async(label,n)=>{await counts().getByText(label+' '+n,{exact:true}).waitFor();};
  await nav('ランキング');
  assert.equal(await attempts(),0);
  await ensureConsent();await buttonOn().click();
  await page.getByText(/MusicBrainz 全体の一時的な利用制限（HTTP 503）/).waitFor();
  await waitForCount('実試行エラー',1);await waitForCount('未照会',7);
  assert.equal(await attempts(),1);
  assert.equal(await page.getByRole('button',{name:/取得失敗/}).count(),1);
  assert.equal(await page.getByRole('button',{name:/未照会（取得一時停止）/}).count(),7);
  assert.ok(await retry().isDisabled());
  await page.screenshot({path:out+'/pause-503-ranking-1100-light.png',fullPage:true});
  // A 40-row analysis view is a manual choice, never a page jump or automatic live send.
  await page.getByRole('button',{name:'集計を40件表示',exact:true}).click();
  await page.getByText('1–12 / 12 件',{exact:true}).first().waitFor();
  assert.equal(await attempts(),1);
  await page.getByRole('button',{name:'8件表示に戻す',exact:true}).click();
  await page.getByText('1–8 / 12 件',{exact:true}).first().waitFor();
  assert.equal(await attempts(),1);
  // Date and filter navigation cannot trigger sends while pause remains sticky.
  await nav('再生履歴');await nav('ランキング');
  await page.waitForTimeout(3000);
  assert.equal(await attempts(),1);
  await page.getByText('再試行可能になりました。自動では再送しません。',{exact:true}).waitFor();
  assert.ok(await retry().isEnabled());
  assert.equal(await page.evaluate(()=>window.__pauseCalls.filter(c=>c.cmd==='online_artwork_resume').length),0);
  // Explicit recovery: one success before 429; that success remains visible.
  await page.evaluate(()=>window.__mode='success-429');
  await retry().focus();await retry().press('Enter');
  await page.getByText(/アクセスを制限しています（HTTP 429）/).waitFor();
  await waitForCount('画像あり',1);await waitForCount('実試行エラー',1);await waitForCount('未照会',6);
  await thumb('匿名曲 01','オンライン代表ジャケット').waitFor();
  assert.equal(await attempts(),3);
  assert.equal(await thumb('匿名曲 01','オンライン代表ジャケット').locator('img').getAttribute('src'),covers[1]);
  // Profile B is opted-out; enabling B still cannot resume the shared provider.
  await page.getByLabel('プロファイル',{exact:true}).selectOption('p2');
  await ensureConsent();await buttonOn().waitFor();assert.equal(await page.getByRole('button',{name:/オンライン代表ジャケット/}).count(),0);
  await ensureConsent();await buttonOn().click();
  await page.getByText(/アクセスを制限しています（HTTP 429）/).waitFor();
  await waitForCount('未照会',8);
  assert.equal(await attempts(),3);
  await page.getByLabel('プロファイル',{exact:true}).selectOption('p1');
  await thumb('匿名曲 01','オンライン代表ジャケット').waitFor();
  assert.equal(await thumb('匿名曲 01','オンライン代表ジャケット').locator('img').getAttribute('src'),covers[1]);
  assert.equal(await attempts(),3);
  // Pause may be shared, but the restored cached image is profile-specific.
  await nav('発掘');
  await thumb('匿名曲 09','曲個別の画像').waitFor();
  await thumb('匿名曲 01','オンライン代表ジャケット').waitFor();
  await page.getByRole('button',{name:'ダーク',exact:true}).click();
  await page.screenshot({path:out+'/pause-cache-discovery-1100-dark.png',fullPage:true});
  await page.getByRole('button',{name:'匿名曲 01 の MusicBrainz / Cover Art Archive 出典を開く',exact:true}).click();
  assert.ok(await page.evaluate(()=>window.__pauseCalls.some(c=>c.cmd==='open_artwork_source')));
  // 429 expiry alone is not a resume. Only the explicit button triggers a timeout scenario.
  await page.waitForTimeout(2800);assert.equal(await attempts(),3);
  await page.evaluate(()=>window.__mode='timeout');
  await retry().click();
  await page.getByText(/Cover Art Archive の応答待ちが時間切れ/).waitFor();
  assert.equal(await attempts(),4);
  assert.equal(await thumb('匿名曲 01','オンライン代表ジャケット').locator('img').getAttribute('src'),covers[1]);
  // ON/OFF cannot bypass provider pause. Hand-added artwork remains.
  await buttonOff().click();await ensureConsent();await buttonOn().waitFor();await thumb('匿名曲 09','曲個別の画像').waitFor();
  await ensureConsent();await buttonOn().click();await page.getByText(/Cover Art Archive の応答待ちが時間切れ/).waitFor();
  assert.equal(await attempts(),4);
  // State restore failure: recognized as a separate pause, not 8 HTTP failures.
  await page.waitForTimeout(2800);await page.evaluate(()=>window.__mode='state_error');
  await retry().click();
  await page.getByText(/保存した取得状態を確認できないため一時停止/).waitFor();
  await waitForCount('実試行エラー',0);
  assert.equal(await attempts(),4);
  // Across widths and themes, paused views remain fully usable without new live calls.
  for(const width of [1440,1100,850,635,375]){
    await page.setViewportSize({width,height:900});
    for(const theme of ['ライト','ダーク']){
      await page.getByRole('button',{name:theme,exact:true}).click();
      for(const name of ['ランキング','発掘']){
        await nav(name);await page.getByText(/保存した取得状態を確認できないため一時停止/).waitFor();
        const dims=await page.evaluate(()=>({scroll:document.documentElement.scrollWidth,view:innerWidth}));
        assert.ok(dims.scroll<=dims.view+1,width+' '+theme+' '+name+' overflow');
        await page.screenshot({path:out+'/pause-'+width+'-'+(theme==='ライト'?'light':'dark')+'-'+(name==='ランキング'?'ranking':'discovery')+'.png',fullPage:true});
      }
    }
  }
  assert.equal(await attempts(),4);
  await page.waitForTimeout(2800);
  await page.evaluate(()=>window.__mode='missing');
  await retry().click();
  await waitForCount('未発見',1);await waitForCount('照合保留',1);await page.getByText(/照合完了/).waitFor();
  assert.ok(await page.evaluate(()=>window.__pauseCalls.some(c=>c.cmd==='online_artwork_cached')));
  assert.ok(await page.evaluate(()=>window.__pauseCalls.every(c=>c.cmd!=='online_artwork_lookup'||c.args.keys.length<=2)));
  assert.deepEqual(errors,[]);assert.deepEqual(outside,[]);
  console.log('PASS pause: 503/global 1 tried +7 deferred; no live lookup across paused scopes, 40/8 views, timeout/429/state error, deadline/explicit resume, cached + manual images, profile isolation, missing/ambiguous, source action and 20 viewport/theme checks; external browser requests 0.');
  await ctx.close();
}finally{await browser.close();}
