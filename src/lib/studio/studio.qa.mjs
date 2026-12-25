// Studio-only regression using synthetic metadata and no external requests.
import {strict as assert} from 'node:assert';
import {createRequire} from 'node:module';
import {mkdir,writeFile} from 'node:fs/promises';
const {chromium}=createRequire(import.meta.url)('playwright');
const url=process.env.ATLAS_UI_URL||'http://127.0.0.1:1436';
assert.match(url,/^http:\/\/127\.0\.0\.1:\d+$/);
const out='.qa/ui-studio';await mkdir(out,{recursive:true});
function fixture(code){
 localStorage.setItem('atlas.language.v1',code);
 localStorage.setItem('atlas-next-theme','light');
 const coverage={from:'2024-12-01',to:'2026-03-15'};
 const secretProfile='Synthetic demo profile A';
 const items=Array.from({length:12},(_,i)=>({rank:i+1,title:i===0?'架空光波 / Fictional Aurora — 超長い架空名'.repeat(9):i===2?'<img src="https://example.invalid/studio-test"> synthetic literal':'Synthetic work '+(i+1),artist:'Synthetic creator '+(i+1),album:'Synthetic album '+(i+1),uri:'spotify:track:'+'X'.repeat(21)+(i%10),ms:9700000-i*440000,plays:42-i,plays30:26-i}));
 window.__studioCalls=[];window.__studioSave=null;window.__saveOutcome='ok';
 const stats={events:427,plays:420,plays30:320,ms:128374000,days:24,zero:3,missing:4,uniqueTracks:86,uniqueArtists:35,uniqueAlbums:46,calendarDays:470,coveredDays:470,source:'extended'};
 const page=(view,rows,opts)=>({view,rows:rows.slice(opts.offset||0,(opts.offset||0)+(opts.limit||40)),total:rows.length,offset:opts.offset||0,limit:opts.limit||40,columns:[],summary:[],note:'Synthetic demo only'});
 window.__TAURI_INTERNALS__={invoke:async(cmd,args={})=>{
  const {id,view,opts={}}=args;
  window.__studioCalls.push(cmd==='save_studio_image'?{cmd,locale:args.locale}:{cmd,id,view,opts});
  switch(cmd){
   case 'profiles':return [{id:'p1',name:secretProfile},{id:'p2',name:'Synthetic demo profile B'}];
   case 'online_artwork_enabled':return false;
   case 'online_artwork_pause':case 'cancel_online_artwork':case 'online_artwork_resume':return null;
   case 'artwork_lookup':case 'online_artwork_cached':return {items:(args.keys??[]).map(key=>({key,data:null,source:null,status:'disabled'})),pause:null};
   case 'save_studio_image':{
    window.__studioSave={dataUrl:args.dataUrl,locale:args.locale};
    if(window.__saveOutcome==='error')throw Error('synthetic write denied');
    return window.__saveOutcome==='cancel'?null:{saved:true};
   }
   case 'query':{
    if(view==='coverage')return coverage;
    if(view==='timeline')return {view,domain:coverage,range:coverage,coverage,grain:'month',rail:[{key:'2026-03',from:'2026-03-01',to:'2026-03-31',ms:stats.ms,plays:stats.plays,events:stats.events,zero:stats.zero,missing:stats.missing,status:'partial'}],rows:[],columns:[],summary:[],note:'Synthetic',coverageSources:[]};
    const no=opts.from==='2024-02-01',missing=opts.from==='2025-02-01',zero=opts.from==='2025-03-01';
    if(view==='habits'){
      let s={...stats};if(no||missing||zero){s={...stats,events:no?0:1,plays:0,plays30:0,ms:zero?0:null,days:0,zero:zero?1:0,missing:missing?1:0,uniqueTracks:0,uniqueArtists:0,uniqueAlbums:0,source:no?null:'extended'};}
      return {view,coverage,range:{from:opts.from||coverage.from,to:opts.to||coverage.to},stats:s,rows:[],summary:[],calendar:[],heatmap:[],sessions:[]};
    }
    if(view==='rankings'){const rows=no||missing||zero?[]:items.map(x=>({...x,title:opts.group==='artist'?x.artist:opts.group==='album'?x.album:x.title}));return page(view,rows,opts);}
    return page(view,items.slice(0,2),opts);
   }
   default:throw Error('Unexpected mock command: '+cmd);
  }
 }};
}
function pngInfo(buffer){
 assert.equal(buffer.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
 const size=[buffer.readUInt32BE(16),buffer.readUInt32BE(20)];
 let offset=8,types=[];
 while(offset+12<=buffer.length){const len=buffer.readUInt32BE(offset),type=buffer.toString('ascii',offset+4,offset+8);types.push(type);offset+=12+len;if(type==='IEND')break;}
 assert.equal(offset,buffer.length);assert.equal(types.at(-1),'IEND');assert(!types.includes('eXIf'));assert(!types.includes('tEXt'));assert(!types.includes('iTXt'));assert(!types.includes('zTXt'));
 return size;
}
const locales=['ja','en','zh-CN','zh-TW','ko'],widths=[375,635,850,1100,1440],cards=['receipt','fan','wall'],ratios=['square','story','wide'],themes=['light','dark'];
const dims={square:[1080,1080],story:[1080,1920],wide:[1600,900]};
const browser=await chromium.launch({channel:'msedge',headless:true}),errors=[],external=[];let layouts=0,pngs=0;
try{
 for(const code of locales){
  const ctx=await browser.newContext({viewport:{width:1440,height:960},locale:'en-US'});
  await ctx.route('**/*',r=>r.request().url().startsWith(url+'/')?r.continue():(external.push(r.request().url()),r.abort()));
  const page=await ctx.newPage();page.on('pageerror',e=>errors.push(e.message));await page.addInitScript(fixture,code);await page.goto(url+(process.env.ATLAS_STUDIO_HARNESS==='1'?'/.qa/ui-studio/harness.html':'/'));
  await page.getByRole('navigation').getByRole('button',{name:/Atlas Studio/i}).click();
  const root=page.locator('.studio-root'),save=page.locator('#studio-save'),preview=root.locator('#studio-preview-image');
  await preview.waitFor();await save.waitFor();await page.waitForFunction(()=>!document.querySelector('#studio-save').disabled);
  await root.locator('.studio-values summary').click();
  let details=await root.locator('.studio-values').innerText();
  assert(await page.locator('#studio-names').isChecked());assert(!(await page.locator('#studio-dates').isChecked()));
  assert(!details.includes('Synthetic demo profile'));assert(!details.includes('spotify:track'));assert(details.includes('Fictional Aurora'));assert(!details.includes('2026-03-15'));
  await page.locator('#studio-names').uncheck();await page.waitForFunction(()=>!document.querySelector('#studio-save').disabled);
  details=await root.locator('.studio-values').innerText();assert(!details.includes('Fictional Aurora'));assert(!details.includes('2026-03-15'));
  await page.locator('#studio-names').check();await page.waitForFunction(()=>!document.querySelector('#studio-save').disabled);
  for(const width of widths){
   await page.setViewportSize({width,height:960});
   assert(await root.evaluate(el=>el.scrollWidth<=el.clientWidth+2),'studio layout overflow '+code+' '+width);
   assert(await preview.evaluate(c=>c.getBoundingClientRect().width<=c.parentElement.clientWidth+1),'canvas overflow');
   layouts++;
  }
  await page.setViewportSize({width:1440,height:960});
  const period=page.locator('#studio-period');
  for(const [p,from] of [['last7','2026-03-09'],['last30','2026-02-14'],['last90','2025-12-16']]){
   await period.selectOption(p);await page.waitForFunction(f=>window.__studioCalls.some(c=>c.view==='habits'&&c.opts.from===f&&c.opts.to==='2026-03-15'),from);
   await page.waitForFunction(()=>!document.querySelector('#studio-save').disabled);
  }
  await period.selectOption('year');await page.locator('#studio-year').fill('2025');await page.waitForFunction(()=>window.__studioCalls.some(c=>c.view==='habits'&&c.opts.from==='2025-01-01'&&c.opts.to==='2025-12-31'));
  await period.selectOption('month');await page.locator('#studio-month').fill('2024-02');await page.waitForFunction(()=>window.__studioCalls.some(c=>c.view==='habits'&&c.opts.from==='2024-02-01'&&c.opts.to==='2024-02-29'));
  await page.waitForFunction(()=>!document.querySelector('#studio-preview-image'));assert(await save.isDisabled());
  await page.locator('#studio-month').fill('2025-02');await preview.waitFor();assert(await root.locator('.studio-values').count());
  await root.locator('.studio-values').evaluate(d=>d.open=true);
  assert((await root.locator('.studio-values').innerText()).includes('—'),'missing time shown separately');
  await page.locator('#studio-month').fill('2025-03');await page.waitForFunction(()=>document.querySelector('.studio-values')?.textContent.includes('0'));
  await period.selectOption('custom');await page.locator('#studio-from').fill('2025-06-01');await page.locator('#studio-to').fill('2025-05-01');
  await page.waitForFunction(()=>!document.querySelector('#studio-preview-image'));assert(await save.isDisabled());
  await page.locator('#studio-to').fill('2025-06-30');await preview.waitFor();
  await period.selectOption('all');await page.waitForFunction(()=>!document.querySelector('#studio-save').disabled);
  await page.locator('#studio-metric').selectOption('plays');await page.locator('#studio-group').selectOption('artist');
  await page.waitForFunction(()=>window.__studioCalls.some(c=>c.view==='rankings'&&c.opts.metric==='plays'&&c.opts.group==='artist'));
  await page.waitForFunction(()=>!document.querySelector('#studio-save').disabled);
  await page.locator('#studio-metric').selectOption('time');await page.waitForFunction(()=>window.__studioCalls.some(c=>c.view==='rankings'&&c.opts.metric==='time'&&c.opts.group==='artist'));
  await page.waitForFunction(()=>!document.querySelector('#studio-save').disabled);
  await page.locator('#studio-metric').selectOption('plays30');await page.locator('#studio-group').selectOption('album');await page.locator('#studio-top').selectOption('10');
  await page.waitForFunction(()=>window.__studioCalls.some(c=>c.view==='rankings'&&c.opts.metric==='plays30'&&c.opts.group==='album'&&c.opts.limit===10));
  await page.waitForFunction(()=>!document.querySelector('#studio-save').disabled);
  await page.locator('#studio-group').selectOption('track');await page.waitForFunction(()=>!document.querySelector('#studio-save').disabled);
  await page.locator('#studio-names').check();await page.locator('#studio-dates').check();
  await root.locator('.studio-values').evaluate(d=>d.open=true);details=await root.locator('.studio-values').innerText();
  assert(details.includes('Fictional Aurora'));assert(details.includes('2026-03-15'));assert(details.includes('<img src='));assert.equal(await root.locator('img').count(),1);assert(!details.includes('spotify:track'));assert(!details.includes('Synthetic demo profile'));
  await page.locator('#studio-names').uncheck();await page.locator('#studio-dates').uncheck();await page.waitForFunction(()=>!document.querySelector('#studio-save').disabled);
  assert(!(await root.locator('.studio-values').innerText()).includes('Fictional Aurora'));
  const anonymousPng=await preview.getAttribute('src');
  await page.evaluate(()=>{window.__studioSave=null;});await save.click();
  await page.waitForFunction(()=>window.__studioSave!==null&&!document.querySelector('#studio-save').disabled);
  assert((await page.evaluate(()=>window.__studioSave.dataUrl))===anonymousPng,'anonymous-mode preview/export parity');
  // Exercise the default-on name mode across all shapes. Use fictional creator names
  // for the exported demo images so no real listening records appear in documentation.
  await page.locator('#studio-group').selectOption('artist');await page.locator('#studio-names').check();await page.waitForFunction(()=>!document.querySelector('#studio-save').disabled);
  for(const kind of cards)for(const ratio of ratios)for(const theme of themes){
   await root.locator(`input[name="studio-kind"][value="${kind}"]`).check();
   await page.locator('#studio-ratio').selectOption(ratio);await page.locator('#studio-theme').selectOption(theme);
   await page.locator('#studio-lang').selectOption(code);
   await page.waitForFunction(d=>{const c=document.querySelector('#studio-preview-image');return c?.naturalWidth===d[0]&&c?.naturalHeight===d[1]&&!document.querySelector('#studio-save').disabled;},dims[ratio]);
   const png=await preview.getAttribute('src');
   await page.evaluate(()=>{window.__studioSave=null;});
   await save.click();await page.waitForFunction(()=>window.__studioSave!==null&&!document.querySelector('#studio-save').disabled);
   const saved=await page.evaluate(()=>window.__studioSave);assert.equal(saved.locale,code);assert(saved.dataUrl===png,'preview exactly exported: '+[code,kind,ratio,theme].join('/'));
   const buffer=Buffer.from(saved.dataUrl.split(',')[1],'base64');assert.deepEqual(pngInfo(buffer),dims[ratio]);assert(buffer.length>4000&&buffer.length<8*1024*1024);pngs++;
   if(code==='ja'&&theme==='light'&&((kind==='receipt'&&ratio==='square')||(kind==='fan'&&ratio==='story')||(kind==='wall'&&ratio==='wide')))await writeFile(out+'/'+kind+'-'+ratio+'-ja.png',buffer);
   if(code==='en'&&kind==='fan'&&ratio==='story'&&theme==='dark')await writeFile(out+'/fan-story-en-dark.png',buffer);
   if(code==='ko'&&kind==='wall'&&ratio==='square'&&theme==='dark')await writeFile(out+'/wall-square-ko-dark.png',buffer);
  }
  if(code==='ja'){
   await page.locator('#studio-lang').selectOption('ko');await page.waitForFunction(()=>document.querySelector('.studio-values div')?.lang==='ko'&&!document.querySelector('#studio-save').disabled);
   assert.equal(await page.locator('html').getAttribute('lang'),'ja');await page.locator('#studio-lang').selectOption('ja');
   await page.locator('#studio-ratio').selectOption('square');await root.locator('input[name="studio-kind"][value="receipt"]').check();await page.locator('#studio-theme').selectOption('light');
   await page.locator('#studio-top').selectOption('5');await page.waitForFunction(()=>!document.querySelector('#studio-save').disabled);await root.locator('.studio-values').evaluate(d=>d.open=false);
   await page.evaluate(()=>window.scrollTo(0,0));await page.screenshot({path:out+'/studio-1440-light.png',fullPage:true});
   await page.setViewportSize({width:375,height:900});await page.evaluate(()=>window.scrollTo(0,0));await page.screenshot({path:out+'/studio-375-light.png',fullPage:true});
   for(const outcome of ['cancel','error']){await page.evaluate(o=>{window.__saveOutcome=o;window.__studioSave=null;},outcome);await save.click();await page.waitForFunction(()=>window.__studioSave&&!document.querySelector('#studio-save').disabled);}
   await page.locator('#studio-names').uncheck();await page.locator('#studio-dates').check();await page.locator('#profile-select').selectOption('p2');
   await page.waitForFunction(()=>document.querySelector('#studio-names').checked&&!document.querySelector('#studio-dates').checked);
   await preview.waitFor();
  }
  await ctx.close();
 }
 assert.deepEqual(errors,[]);assert.deepEqual(external,[]);
 console.log('Studio PASS',layouts,'width/language layouts,',pngs,'PNG renders + privacy/period/empty/missing/cancel/profile checks');
} finally{await browser.close();}
