// Anonymous synthetic playlist name/restore UI QA. No real database, ZIP, or external network.
import {strict as assert} from 'node:assert';
import {createRequire} from 'node:module';
import {mkdir,readFile} from 'node:fs/promises';
const {chromium}=createRequire(import.meta.url)('playwright');
const ts=createRequire(import.meta.url)('typescript');
const url=process.env.ATLAS_UI_URL||'http://127.0.0.1:1440';assert.match(url,/^http:\/\/127\.0\.0\.1:\d+$/);
const out='.qa/ui-playlists';await mkdir(out,{recursive:true});
const langs=['ja','en','zh-CN','zh-TW','ko'];
function dict(raw){const ast=ts.createSourceFile('dictionary.ts',raw,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);let ex=ast.statements.find(x=>ts.isExportAssignment(x)).expression;while(ts.isAsExpression(ex)||ts.isSatisfiesExpression(ex))ex=ex.expression;const unpack=n=>ts.isObjectLiteralExpression(n)?Object.fromEntries(n.properties.map(p=>[p.name.text,unpack(p.initializer)])):ts.isStringLiteral(n)?n.text:(()=>{throw Error('Unexpected dictionary syntax')})();return unpack(ex);}
const domains=await Promise.all(['ui-playlists','data-playlist-refresh','data-listening'].map(async f=>dict(await readFile('src/lib/i18n/'+f+'.ts','utf8'))));const dictionaries={};
for(const code of langs)dictionaries[code]=Object.assign({},dict(await readFile('src/lib/i18n/'+code+'.ts','utf8')),...domains.map(d=>d[code]));
for(const domain of domains)for(const code of langs){assert.deepEqual(Object.keys(domain[code]).sort(),Object.keys(domain.ja).sort());for(const [k,v] of Object.entries(domain[code]))assert.deepEqual([...v.matchAll(/\{\w+\}/g)].map(x=>x[0]).sort(),[...domain.ja[k].matchAll(/\{\w+\}/g)].map(x=>x[0]).sort(),code+' '+k);}
const longName='Synthetic long playlist · '+'LongNameWithoutSpaces'.repeat(9)+' <b>literal</b>';
function mock(longName){
 const mk=(listId,name,items,uri=null,status='known')=>({listId,name,title:status==='known'?name:'プレイリスト '+listId,uri,items,dated:items,nameStatus:status,...(status==='known'?{}:{titleKey:'data.listening.playlist_number',titleParams:{number:listId}})});
 const fresh=[mk(1,longName,3),mk(2,'プレイリスト 12',1),mk(3,'ui.app.001',0),mk(4,'Shared name',2),mk(5,'Shared name',1,'spotify:playlist:'+'P'.repeat(22)),mk(6,null,0,null,'missing'),mk(7,'\uFEFF',1),...Array.from({length:41},(_,i)=>mk(i+8,'Synthetic list '+(i+8),1))];
 const old=[mk(1,null,5,null,'legacy'),mk(2,null,3,null,'legacy'),mk(4,null,9,null,'legacy')];
 const restored=[mk(1,'Restored synthetic one',5),mk(2,'Restored synthetic two',3),mk(4,null,9,null,'missing')];
 const p3=[mk(1,null,1,null,'missing'),mk(2,null,0,null,'missing')];
 let done=false,nextJob=0;const jobs={},tokens={};
 const coverage={from:'2025-01-01',to:'2025-02-01'};
 function lists(id){return id==='fresh'?fresh:id==='legacy'?(done?restored:old):id==='unnamed'?p3:[];}
 const metadata=id=>({metadataStatus:id==='legacy'&&!done?'legacy':id==='none'?'none':'complete',restoreAvailable:id==='legacy'&&!done,missingNameCount:lists(id).filter(x=>x.nameStatus!=='known').length});
 const itemRows=meta=>Array.from({length:meta?.items??0},(_,i)=>{const uri='spotify:track:'+'X'.repeat(19)+String(meta.listId*10+i).padStart(3,'0');return {id:meta.listId*100+i+1,listId:meta.listId,title:'Synthetic item '+meta.listId+'-'+(i+1),artist:'Anonymous ensemble',album:'Synthetic record',uri,media:'music',addedDate:'2025-01-01',ms:60000,detailKey:{view:'track_detail',opts:{uri}}};});
 const columns=[{key:'title',label:'Synthetic item'},{key:'artist',label:'Artist'},{key:'album',label:'Album'},{key:'addedDate',label:'Added'}];
 const listColumns=[{key:'title',label:'Playlist'},{key:'items',label:'Items'},{key:'dated',label:'Dated items'}];
 const page=(v,o,rows,cols=columns,extra={})=>({view:v,rows:rows.slice(o.offset??0,(o.offset??0)+(o.limit??40)),columns:cols,total:rows.length,offset:o.offset??0,limit:o.limit??40,summary:[],note:'Synthetic fixture',...extra});
 function playlist(id,o){
  const all=lists(id);const info=metadata(id);const q=String(o.q??'').toLowerCase();
  if(o.listId!==undefined){const meta=all.find(x=>x.listId===o.listId)??null;const rows=itemRows(meta).filter(r=>!q||[r.title,r.artist,r.album].some(x=>x.toLowerCase().includes(q)));return page('playlists',o,rows,columns,{...info,playlist:meta});}
  const rows=all.filter(meta=>!q||String(meta.name??meta.title).toLowerCase().includes(q)||String(meta.listId)===q||itemRows(meta).some(r=>r.title.toLowerCase().includes(q)));
  rows.sort((a,b)=>o.sort==='name'?String(a.name??'~~~').localeCompare(String(b.name??'~~~'))||a.listId-b.listId:o.sort==='items'?b.items-a.items||a.listId-b.listId:a.listId-b.listId);return page('playlists',o,rows,listColumns,info);
 }
 const preview={lists:4,items:17,namedLists:3,missingNames:1,emptyLists:1,heldEmptyLists:1,alreadyKnown:0,toRestore:3,restorableNamedLists:2,changed:true,noChange:false,match:'normalized_items',knownAccountReceipt:false,accountVerified:false};
 window.__playlistCalls=[];window.__playlistMode='valid';
 window.__TAURI_INTERNALS__={invoke:async(cmd,payload={})=>{
  window.__playlistCalls.push({cmd,payload});
  if(cmd==='profiles')return [{id:'fresh',name:'Anonymous fresh'},{id:'legacy',name:'Anonymous legacy'},{id:'unnamed',name:'Anonymous unnamed'},{id:'none',name:'Anonymous empty'}];
  if(cmd==='online_artwork_enabled')return false;
  if(cmd==='online_artwork_pause'||cmd==='cancel_online_artwork')return null;
  if(cmd==='artwork_lookup')return {items:payload.keys.map(key=>({key,source:null,data:null}))};
  if(cmd==='query'){
   const id=payload.id,o=payload.opts??{},v=payload.view;
   if(v==='coverage')return coverage;
   if(v==='timeline')return page(v,o,[],[],{domain:coverage,range:coverage,coverage,grain:'month',rail:[],summary:[]});
   if(v==='playlists')return playlist(id,o);
   if(v==='track_detail'){const r=lists(id).flatMap(itemRows).find(x=>x.uri===o.uri);return {...page(v,o,r?[r]:[]),subject:{title:r?.title,artist:r?.artist,album:r?.album,uri:o.uri,identity:'uri',links:{}},stats:{ms:60000,events:1,plays:1,plays30:1,days:1,missing:0},lifetimeStats:{ms:60000,events:1,plays:1},monthly:[],years:[],related:{},breakdown:{}};}
   return page(v,o,[]);
  }
  if(cmd==='preview_playlist_refresh'){
   if(payload.id!=='legacy'||done)throw 'data.playlist.noEvidence';
   if(window.__playlistMode==='picker-cancel')return null;
   const id='job'+(++nextJob),token='synthetic-token-'+nextJob;
   if(window.__playlistMode==='mismatch'){jobs[id]={id,phase:'error',done:1,total:1,label:'Mismatch',errorKey:'data.playlist.itemsMismatch'};return id;}
   if(window.__playlistMode==='running'){jobs[id]={id,phase:'running',done:1,total:4,label:'Comparing',labelKey:'data.job.playlistComparing'};return id;}
   tokens[token]=payload.id;jobs[id]={id,phase:'done',done:1,total:1,label:'Preview ready',labelKey:'data.job.playlistPreviewReady',result:{...preview,kind:'playlist_refresh_preview',token}};return id;
  }
  if(cmd==='apply_playlist_refresh'){
   if(tokens[payload.token]!==payload.id)throw 'data.playlist.previewExpired';delete tokens[payload.token];
   if(window.__playlistMode==='expired')throw 'data.playlist.previewExpired';
   done=true;const id='job'+(++nextJob);jobs[id]={id,phase:'done',done:1,total:1,label:'Restored',labelKey:'data.job.playlistRefreshDone',result:{...preview,kind:'playlist_refresh'}};return id;
  }
  if(cmd==='discard_playlist_refresh'){if(tokens[payload.token]===payload.id)delete tokens[payload.token];return null;}
  if(cmd==='cancel_job'){jobs[payload.job]={id:payload.job,phase:'cancelled',done:1,total:4,label:'Cancelled'};return null;}
  if(cmd==='job_status')return jobs[payload.job];
  throw 'Unexpected mock IPC '+cmd;
 }};
}
const errors=[],external=[];
const browser=await chromium.launch({channel:'msedge',headless:true});
const context=await browser.newContext({viewport:{width:1440,height:960},locale:'en-US',timezoneId:'Asia/Tokyo'});
await context.route('**/*',r=>r.request().url().startsWith(url+'/')||r.request().url().startsWith('data:')?r.continue():(external.push(r.request().url()),r.abort()));
const page=await context.newPage();page.on('pageerror',e=>errors.push(String(e)));await page.addInitScript(mock,longName);
const d=dictionaries.en;
const calls=()=>page.evaluate(()=>window.__playlistCalls);
const name=id=>page.locator('[data-playlist-id="'+id+'"]');
const selectProfile=async id=>{await page.locator('#profile-select').selectOption(id);await page.waitForFunction(id=>window.__playlistCalls.some(c=>c.cmd==='query'&&c.payload.id===id&&c.payload.view==='playlists'),id);};
const modal=page.locator('.playlist-restore-dialog');
const setMode=mode=>page.evaluate(mode=>window.__playlistMode=mode,mode);
async function fit(tag){const s=await page.evaluate(()=>({w:innerWidth,scroll:document.documentElement.scrollWidth}));assert.ok(s.scroll<=s.w+1,tag+JSON.stringify(s));}
async function shot(n){await page.evaluate(()=>{document.activeElement?.blur();if(innerWidth<500&&!document.querySelector('dialog[open]'))document.querySelector('.results-section')?.scrollIntoView({block:'start'});else window.scrollTo(0,0);});await page.screenshot({path:out+'/'+n+'.png',fullPage:false,animations:'disabled'});}
async function openRestore(labels){await page.getByRole('button',{name:labels['ui.playlist.restoreOpen'],exact:true}).click();await modal.waitFor();}
async function pick(labels){await modal.getByRole('button',{name:labels['ui.playlist.pick'],exact:true}).click();}
async function discard(labels){await modal.getByRole('button',{name:labels['ui.playlist.discard'],exact:true}).click();await modal.waitFor({state:'detached'});}
let checks=0;
try{
 await page.goto(url);await page.locator('#language-select').selectOption('en');
 await page.locator('nav').getByRole('button',{name:d['ui.app.139'],exact:true}).click();await name(1).waitFor();
 assert.equal(await name(1).textContent(),longName);assert.equal(await name(2).textContent(),'プレイリスト 12');assert.equal(await name(3).textContent(),'ui.app.001');assert.equal(await name(7).textContent(),'\uFEFF');
 assert.equal(await name(1).locator('b').count(),0);assert.equal(await name(4).textContent(),await name(5).textContent());
 assert.equal(await page.locator('.playlist-restore-banner').count(),0);
 // Fresh empty playlist is selectable, with its exact raw name and no fake link.
 await name(3).click();await page.locator('.playlist-detail-name').waitFor();assert.equal(await page.locator('.playlist-detail-name').textContent(),'ui.app.001');
 await page.getByRole('heading',{name:d['ui.playlist.emptyTitle'],exact:true}).waitFor();assert.equal(await page.locator('.playlist-detail-header a').count(),0);
 await page.getByRole('button',{name:d['ui.app.138'],exact:true}).click();await name(3).waitFor();
 // Shared names preserve IDs; search and order stay intact across item detail and return.
 await page.locator('#playlist-sort').selectOption('name');await page.locator('#search').fill('Shared name');await page.waitForFunction(()=>window.__playlistCalls.some(c=>c.payload.view==='playlists'&&c.payload.opts.q==='Shared name'&&c.payload.opts.sort==='name'));await name(4).waitFor();
 await name(4).click();await page.getByText('Synthetic item 4-1',{exact:true}).waitFor();assert.ok((await calls()).some(c=>c.payload.view==='playlists'&&c.payload.opts.listId===4));
 await page.locator('#search').fill('item 4-1');await page.waitForFunction(()=>window.__playlistCalls.some(c=>c.payload.view==='playlists'&&c.payload.opts.listId===4&&c.payload.opts.q==='item 4-1'));
 await page.locator('.detail-launch').first().click();await page.locator('.detail-dialog').waitFor();await page.keyboard.press('Escape');await page.locator('.detail-dialog').waitFor({state:'detached'});assert.equal(await page.locator('#search').inputValue(),'item 4-1');
 await page.getByRole('button',{name:d['ui.app.138'],exact:true}).click();await name(4).waitFor();assert.equal(await page.locator('#search').inputValue(),'Shared name');assert.equal(await page.locator('#playlist-sort').inputValue(),'name');assert.equal(await name(4).evaluate(el=>document.activeElement===el),true);
 await name(5).click();await page.getByText('Synthetic item 5-1',{exact:true}).waitFor();assert.equal(await page.locator('.playlist-detail-name').textContent(),'Shared name');assert.ok((await page.locator('.playlist-uri').textContent()).includes('spotify:playlist:'));assert.equal(await page.locator('.playlist-detail-header a').count(),0);
 await page.getByRole('button',{name:d['ui.app.138'],exact:true}).click();await name(5).waitFor();
 // Page and focus restoration by stable local list ID.
 await page.locator('#search').fill('');await page.locator('#playlist-sort').selectOption('id');await name(1).waitFor();
 await page.locator('.pagination-top').getByRole('button',{name:d['ui.app.173'],exact:true}).click();await name(41).waitFor();
 await name(41).scrollIntoViewIfNeeded();const scroll=await page.evaluate(()=>scrollY);await name(41).click();await page.getByText('Synthetic item 41-1',{exact:true}).waitFor();await page.getByRole('button',{name:d['ui.app.138'],exact:true}).click();await name(41).waitFor();assert.equal(await name(41).evaluate(el=>document.activeElement===el),true);assert.ok(Math.abs((await page.evaluate(()=>scrollY))-scroll)<15);
 await selectProfile('unnamed');await name(1).waitFor();assert.equal(await page.locator('.playlist-restore-banner').count(),0);
 await selectProfile('none');await page.locator('.playlist-table').waitFor({state:'detached'});assert.equal(await page.locator('.playlist-restore-banner').count(),0);
 // Legacy comparison never commits automatically, blocks mismatches, handles picker/job cancellation and expired token.
 await selectProfile('legacy');await page.locator('.playlist-restore-banner').waitFor();
 await setMode('picker-cancel');await openRestore(d);await pick(d);await modal.getByRole('button',{name:d['ui.playlist.pick'],exact:true}).waitFor();await modal.getByRole('button',{name:d['ui.app.076'],exact:true}).last().click();await modal.waitFor({state:'detached'});
 await setMode('mismatch');await openRestore(d);await pick(d);await modal.getByRole('alert').waitFor();assert.equal(await modal.getByRole('alert').textContent(),d['data.playlist.itemsMismatch']);assert.equal(await modal.locator('.update-confirm input').count(),0);await modal.getByRole('button',{name:d['ui.app.076'],exact:true}).last().click();
 await setMode('running');await openRestore(d);await pick(d);await modal.getByRole('button',{name:d['ui.app.081'],exact:true}).click();await modal.getByText(d['ui.playlist.cancelled'],{exact:true}).waitFor();await modal.getByRole('button',{name:d['ui.app.076'],exact:true}).last().click();
 await setMode('valid');await openRestore(d);await pick(d);await modal.locator('.update-confirm').waitFor();assert.equal(await modal.locator('.history-update-footer .primary-button').isDisabled(),true);assert.equal(await page.locator('#profile-select').isDisabled(),true);await discard(d);assert.equal((await calls()).filter(c=>c.cmd==='apply_playlist_refresh').length,0);assert.ok((await calls()).some(c=>c.cmd==='discard_playlist_refresh'));
 // All five languages, widths, themes: literal names, missing/empty list and legacy preview.
 for(const code of (process.env.ATLAS_FAST?[]:langs)){const labels=dictionaries[code];await page.locator('#language-select').selectOption(code);
  for(const w of [1440,1100,850,635,375]){await page.setViewportSize({width:w,height:960});
   for(const theme of ['035','036']){
    await page.getByRole('button',{name:labels['ui.app.'+theme],exact:true}).click();await selectProfile('fresh');await name(1).waitFor();
    assert.equal(await name(1).textContent(),longName);assert.equal(await name(2).textContent(),'プレイリスト 12');assert.equal(await name(3).textContent(),'ui.app.001');assert.equal(await name(7).textContent(),'\uFEFF');
    assert.equal(await name(6).textContent(),labels['data.listening.playlist_number'].replace('{number}','6'));await fit(code+' '+w+' '+theme+' list');checks++;
    if(code==='en'&&w===1440&&theme==='035')await shot('list-1440-en-light');if(w===375&&theme==='036')await shot('list-375-'+code+'-dark');
    await name(3).click();await page.getByRole('heading',{name:labels['ui.playlist.emptyTitle'],exact:true}).waitFor();await fit(code+' '+w+' '+theme+' empty');checks++;
    await page.getByRole('button',{name:labels['ui.app.138'],exact:true}).click();await name(3).waitFor();
    await selectProfile('legacy');await page.locator('.playlist-restore-banner').waitFor();await openRestore(labels);await pick(labels);await modal.locator('.update-confirm').waitFor();assert.equal(await modal.locator('.history-update-footer .primary-button').isDisabled(),true);await fit(code+' '+w+' '+theme+' preview');checks++;
    if(code==='en'&&w===1440&&theme==='035')await shot('restore-1440-en-light');if(w===375&&theme==='036')await shot('restore-375-'+code+'-dark');await discard(labels);
   }
  }
 }
 await page.locator('#language-select').selectOption('en');await page.setViewportSize({width:1100,height:960});
 await setMode('expired');await openRestore(d);await pick(d);await modal.locator('.update-confirm input').check();await modal.locator('.history-update-footer .primary-button').click();await modal.getByRole('alert').waitFor();assert.equal(await modal.getByRole('alert').textContent(),d['data.playlist.previewExpired']);
 await setMode('valid');await pick(d);await modal.locator('.update-confirm input').check();await modal.locator('.history-update-footer .primary-button').click();await modal.getByRole('heading',{name:d['ui.playlist.done'],exact:true}).waitFor();await modal.getByRole('button',{name:d['ui.app.076'],exact:true}).last().click();await modal.waitFor({state:'detached'});
 await name(1).waitFor();assert.equal(await name(1).textContent(),'Restored synthetic one');assert.equal(await name(2).textContent(),'Restored synthetic two');assert.equal(await name(3).count(),0);assert.equal(await page.locator('.playlist-restore-banner').count(),0);
 const applyCalls=(await calls()).filter(c=>c.cmd==='apply_playlist_refresh');assert.ok(applyCalls.every(c=>c.payload.id==='legacy'&&c.payload.token.startsWith('synthetic-token-')));assert.equal(applyCalls.length,2);
 await selectProfile('fresh');await name(1).waitFor();assert.equal(await name(1).textContent(),longName);
 assert.ok((await calls()).every(c=>!['open_track','open_entity','set_online_artwork','online_artwork_lookup'].includes(c.cmd)));
 assert.deepEqual(errors,[]);assert.deepEqual(external,[]);
 console.log('PASS '+checks+' responsive playlist/empty/preview conditions; raw names and same-name IDs, sort/search/page/detail/return, no invented links, match/mismatch/expiry, picker/job/preview cancellation, explicit confirmed apply and profile isolation. External 0, JS exceptions 0');
}catch(e){console.error('Synthetic diagnostic',JSON.stringify((await calls()).slice(-8)));await page.screenshot({path:out+'/failure.png'}).catch(()=>{});throw e;}finally{await context.close();await browser.close();}
