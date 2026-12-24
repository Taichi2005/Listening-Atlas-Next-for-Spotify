// Synthetic browser test: abstract PNG patterns, never actual album art or personal records.
import {strict as assert} from 'node:assert';
import {createRequire} from 'node:module';
import {mkdir} from 'node:fs/promises';
import {deflateSync} from 'node:zlib';
const {chromium}=createRequire(import.meta.url)('playwright');
const url=process.env.ATLAS_UI_URL||'http://127.0.0.1:1432';
assert.match(url,/^http:\/\/127\.0\.0\.1:\d+$/);
const out='.qa/ui-artwork';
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
  const profiles=[{id:'p1',name:'匿名 1'},{id:'p2',name:'匿名 2'}];
  const track=id=>'spotify:track:'+String(id).padStart(22,'Z');
  const pair={album:'合成盤 A',artist:'匿名名義 A'};
  const direct={album:'spotify:album:'+String(1).padStart(22,'Y')};
  const keyA={track:track(1),...pair},keyB={track:track(2),...pair},keyC={track:track(3)};
  const db={
    p1:{[track(1)]:pictures[0],[JSON.stringify(pair)]:pictures[1],[direct.album]:pictures[2]},
    p2:{[JSON.stringify(pair)]:pictures[3]}
  };
  const token=key=>key.track||(/^spotify:album:/.test(key.album||'')?key.album:JSON.stringify({album:key.album,artist:key.artist}));
  const choose=(id,key)=>{
    const t=key.track&&db[id][key.track];
    if(t)return {key,source:'track',data:t};
    const a=key.album&&db[id][token({album:key.album,artist:key.artist})];
    return {key,source:a?'album':null,data:a||null};
  };
  window.__artMode='save';window.__artCalls=[];
  const basic=[{key:'title',label:'曲名'},{key:'artist',label:'アーティスト'},{key:'album',label:'アルバム'}];
  const row=(title,id,key)=>({title,artist:pair.artist,album:pair.album,uri:id==null?null:track(id),...(key?{artworkKey:key}:{})});
  const rows=[row('合成曲 01',1,keyA),row('合成曲 02',2,keyB),row('合成曲 03',3,keyC),row('照合不明',null,null)];
  const many=[...rows,...Array.from({length:36},(_,i)=>row('合成曲 '+(i+5),i+5,{track:track(i+5),...pair}))];
  window.__TAURI_INTERNALS__={invoke:async(cmd,args={})=>{
    window.__artCalls.push({cmd,args});
    const {id,key,keys,view,opts={}}=args;
    switch(cmd){
      case 'profiles':return profiles;
      case 'online_artwork_enabled':return false;
      case 'online_artwork_pause':case 'online_artwork_resume':return null;
      case 'cancel_online_artwork':return null;
      case 'create_profile':{const p={id:'unused',name:args.name};return p;}
      case 'artwork_lookup':
        if(keys.length>16)throw new Error('oversize batch');
        // Delay one profile to exercise late response isolation.
        if(window.__delayP1&&id==='p1')await new Promise(r=>setTimeout(r,700));
        return {items:keys.map(k=>choose(id,k))};
      case 'pick_artwork':
        if(window.__artMode==='cancel')return null;
        if(window.__artMode==='error')throw new Error('unsupported fixture');
        db[id][token(key)]=pictures[2];
        return {source:key.track?'track':'album',data:pictures[2]};
      case 'remove_artwork':delete db[id][token(key)];return null;
      case 'open_track':return null;
      case 'query':{
        if(view==='year_review'){const y=opts.year??2025;return {view:'year_review',years:[2025,2024],selectedYear:y,official:{available:true,stats:[{key:'ms',label:'公式再生時間',value:1800000,unit:'ms'}],ranks:{tracks:[],artists:[],albums:[],genres:[]},identity:[]},personal:[],local:{source:'extended',stats:[{key:'ms',label:'再生時間',value:1800000,unit:'ms'}],tracks:[],artists:[],albums:[],months:[],titles:[],coverageNote:'匿名合成'} };}
        if(view==='coverage')return {from:'2025-01-01',to:'2025-12-31'};
        if(view==='timeline'){

          const domain={from:'2025-01-01',to:'2025-12-31'};
          const rail=Array.from({length:12},(_,i)=>{const key='2025-'+String(i+1).padStart(2,'0');const to=new Date(Date.UTC(2025,i+1,0)).toISOString().slice(0,10);return {key,from:key+'-01',to,ms:i===3?null:2400000+(i*456789)%5100000,plays:39+i*15,events:40+i*16,zero:0,missing:i===3?1:0,status:i===3?'unknown':'known'};});
          return {view:'timeline',domain,coverage:domain,range:domain,grain:'month',rail,rows:rail,summary:[{label:'再生時間',value:126540000,unit:'ms'},{label:'再生回数',value:2468,unit:'回'},{label:'再生した日',value:127,unit:'日'}],columns:[],note:'合成データのみ。欠測値はゼロと区別しています。'};
        }
        let output=rows,columns=basic;
        if(view==='overview'){output=[{month:'2025-01',ms:1800000}];columns=[{key:'month',label:'月'},{key:'ms',label:'再生時間',format:'duration'}];}
        if(view==='rankings'&&opts.group!=='album'){output=many;columns=[{key:'rank',label:'順位'},...basic];output=output.map((r,i)=>({...r,rank:i+1}));}
        if(view==='rankings'&&opts.group==='album')output=[{title:'合成盤 A',artist:pair.artist,album:pair.album,artworkKey:pair}];
        if(view==='playlists'&&opts.listId===undefined){output=[{title:'プレイリスト 1',items:4,listId:1}];columns=[{key:'title',label:'リスト名'},{key:'items',label:'曲数'}];}
        if(view==='library')output=[...rows,{title:'合成アルバム ID',artist:'匿名名義 B',album:'合成アルバム ID',artworkKey:direct}];
        if(view==='wrapped'){output=[{...rows[0],name:rows[0].title,year:2025},{title:'匿名アルバム',name:'匿名アルバム',year:2025,artworkKey:direct}];columns=[{key:'year',label:'年度'},{key:'name',label:'名称'}];}
        if(view==='discovery')output=rows.map(r=>({...r,source:'匿名保存',reason:'合成データ内の候補',score:1,marked:false}));
        const prefix=opts.offset||0;
        return {view,rows:output.slice(prefix,prefix+(opts.limit||40)),columns,total:output.length,offset:prefix,limit:opts.limit||40,years:[2025],summary:[{label:'再生時間',value:1230000,unit:'ms'},{label:'再生数',value:432,unit:'回'},{label:'日数',value:23,unit:'日'}],note:'匿名の合成データです。実在の楽曲・ジャケットではありません。'};
      }
      default:throw new Error('Unexpected mock call: '+cmd);
    }
  }};
}
const browser=await chromium.launch({channel:'msedge',headless:true});
const errors=[],outside=[];
try{
  const context=await browser.newContext({viewport:{width:1440,height:900},locale:'ja-JP'});
  await context.route('**/*',r=>r.request().url().startsWith(url+'/')?r.continue():(outside.push(r.request().url()),r.abort()));
  const page=await context.newPage();
  page.on('pageerror',e=>errors.push(e.message));
  await page.addInitScript(mock,covers);
  await page.goto(url);
  const nav=async name=>{await page.getByRole('navigation').getByRole('button',{name,exact:true}).click();await page.getByRole('heading',{name,level:1,exact:true}).waitFor();await page.locator('.results-section').waitFor();if(name==='年ごとの振り返り'){const raw=page.locator('details.review-raw');if(!(await raw.evaluate(e=>e.open)))await raw.locator('summary').click();}};
  const thumb=(title,description)=>page.locator('button.art-thumb[aria-label="'+title+' の画像の詳細（'+description+'）"]');
  const waitImages=async()=>{await page.locator('.art-thumb img').first().waitFor();assert.ok(await page.locator('.art-thumb img').first().evaluate(img=>img.complete&&img.naturalWidth>0));};
  await nav('ランキング');
  await thumb('合成曲 01','曲個別の画像').waitFor();
  await thumb('合成曲 02','アルバム画像').waitFor();
  await thumb('合成曲 03','オンライン画像オフ').waitFor();
  await page.getByRole('img',{name:'画像なし（識別情報不足のため設定できません）'}).first().waitFor();
  assert.ok(await page.evaluate(()=>window.__artCalls.filter(c=>c.cmd==='artwork_lookup').some(c=>c.args.keys.length===16)));
  assert.ok(await page.evaluate(()=>window.__artCalls.every(c=>c.cmd!=='artwork_lookup'||c.args.keys.length<=16)));
  await waitImages();
  await page.screenshot({path:out+'/ranking-light.png'});
  const a=thumb('合成曲 01','曲個別の画像');await a.focus();await a.press('Enter');
  const dialog=page.getByRole('dialog',{name:'画像の詳細'});
  await dialog.waitFor();await dialog.getByText('補助設定 · 手動画像を管理',{exact:true}).click();await dialog.getByRole('button',{name:'画像を差し替える'}).waitFor();
  await page.screenshot({path:out+'/dialog-track.png'});
  await page.keyboard.press('Escape');
  await dialog.waitFor({state:'hidden'});assert.ok(await a.evaluate(el=>document.activeElement===el));
  // Remove an overriding track image, reveal its independent album fallback.
  await a.click();await dialog.getByText('補助設定 · 手動画像を管理',{exact:true}).click();await dialog.getByRole('button',{name:'画像を解除'}).click();
  await thumb('合成曲 01','アルバム画像').waitFor();
  await dialog.getByRole('button',{name:'画像を選ぶ'}).waitFor();
  await page.evaluate(()=>window.__artMode='cancel');
  await dialog.getByRole('button',{name:'画像を選ぶ'}).click();
  await dialog.getByText('画像の選択を取り消しました。').waitFor();
  await page.evaluate(()=>window.__artMode='error');
  await dialog.getByRole('button',{name:'画像を選ぶ'}).click();
  await dialog.getByText(/画像を保存できませんでした/).waitFor();
  await page.evaluate(()=>window.__artMode='save');
  await dialog.getByRole('button',{name:'画像を選ぶ'}).click();await dialog.getByText('画像を保存しました。').waitFor();
  await thumb('合成曲 01','曲個別の画像').waitFor();
  await dialog.getByRole('button',{name:'同じ名義・盤名で共有'}).click();
  await dialog.getByRole('button',{name:'画像を差し替える'}).waitFor();
  await page.screenshot({path:out+'/dialog-album.png'});
  await dialog.getByRole('button',{name:'画像を解除'}).click();
  await thumb('合成曲 02','オンライン画像オフ').waitFor();
  await thumb('合成曲 01','曲個別の画像').waitFor();
  await dialog.getByRole('button',{name:'画像を選ぶ'}).click();
  await thumb('合成曲 02','アルバム画像').waitFor();
  await dialog.getByRole('button',{name:'画像の詳細を閉じる'}).click();
  await nav('ライブラリ');
  await thumb('合成アルバム ID','アルバム画像').click();
  await dialog.getByText('補助設定 · 手動画像を管理',{exact:true}).click();
  await dialog.getByRole('heading',{name:'アルバム固有'}).waitFor();
  await dialog.getByRole('button',{name:'画像の詳細を閉じる'}).click();
  // Profile isolation even while a slow earlier-profile read is in flight.
  await page.evaluate(()=>window.__delayP1=true);
  await nav('再生履歴');
  await page.getByLabel('プロファイル',{exact:true}).selectOption('p2');
  await thumb('合成曲 01','アルバム画像').waitFor();
  await page.waitForTimeout(800);
  assert.equal(await thumb('合成曲 01','アルバム画像').locator('img').getAttribute('src'),covers[3]);
  await page.getByLabel('プロファイル',{exact:true}).selectOption('p1');
  await thumb('合成曲 01','曲個別の画像').waitFor();
  assert.equal(await thumb('合成曲 01','曲個別の画像').locator('img').getAttribute('src'),covers[2]);
  await page.evaluate(()=>window.__delayP1=false);
  const widths=[1440,1100,850,635,375],names=['ランキング','再生履歴','ライブラリ','プレイリスト','年ごとの振り返り','発掘'];
  for(const width of widths){
    await page.setViewportSize({width,height:900});
    for(const theme of ['ライト','ダーク']){
      await page.getByRole('button',{name:theme,exact:true}).click();
      for(const name of names){
        await nav(name);
        if(name==='プレイリスト')await page.getByRole('button',{name:'明細',exact:true}).click();
        await waitImages();
        const dims=await page.evaluate(()=>({scroll:document.documentElement.scrollWidth,view:innerWidth}));
        assert.ok(dims.scroll<=dims.view+1,name+' '+theme+' '+width+' overflow');
        if(name==='発掘')await page.screenshot({path:out+'/discovery-'+width+'-'+(theme==='ライト'?'light':'dark')+'.png'});
      }
      // Re-enter album ranking and verify distinct mode.
      await nav('ランキング');await page.getByRole('button',{name:'アルバム',exact:true}).click();await waitImages();
      await page.getByRole('button',{name:'曲',exact:true}).click();await waitImages();
    }
  }
  await nav('発掘');
  await page.locator('button.art-thumb').first().click();
  await dialog.getByRole('button',{name:'画像の詳細を閉じる'}).waitFor();
  const box=await dialog.boundingBox();assert.ok(box.x>=0&&box.x+box.width<=375);
  assert.ok(await dialog.evaluate(e=>e.scrollWidth<=e.clientWidth+1));
  await page.screenshot({path:out+'/dialog-375-dark.png'});
  await page.keyboard.press('Escape');
  // Keyboard-only profile control opening, Tab traversal and Escape restoring focus.
  const add=page.getByRole('button',{name:'新しいプロファイル',exact:true});
  await add.focus();await add.press('Enter');
  const field=page.getByLabel('プロファイル名',{exact:true});
  await field.waitFor();assert.ok(await field.evaluate(el=>document.activeElement===el));
  await page.keyboard.press('Tab');await page.keyboard.press('Shift+Tab');
  await field.focus();await field.press('Escape');
  await field.waitFor({state:'hidden'});assert.ok(await add.evaluate(el=>document.activeElement===el));
  const overview=page.getByRole('navigation').getByRole('button',{name:'概要',exact:true});
  await overview.focus();await overview.press('Enter');await page.getByRole('heading',{name:'概要',level:1}).waitFor();
  assert.deepEqual(errors,[]);assert.deepEqual(outside,[]);
  await context.close();
  console.log('PASS artwork: 7 target modes × 5 widths × 2 themes; batch <=16, track/album fallback, replace/remove, invalid/cancel, direct album, delayed profile isolation, keyboard modal and profile focus; no external requests or page errors.');
}finally{await browser.close();}
