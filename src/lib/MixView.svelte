<script lang="ts">
 import {onDestroy,untrack} from 'svelte';
 import {locale,errorMessageKey} from './i18n';
 import {query,saveMix} from './bridge';
 import {canonicalTrack,shownCount,type InsightProps,type MixOptions,type MixResult,type BucketName} from './advanced';
 import {validDate} from './model';
 import DataTable from './DataTable.svelte';
 import Stats from './Stats.svelte';
 import Empty from './Empty.svelte';
 import InsightNote from './InsightNote.svelte';
 import Icon from './Icon.svelte';
 let {profileId,refreshId,onDetail,onError}:InsightProps=$props();
 const buckets:BucketName[]=['familiar','new','rediscovery'];
 let count=$state(30),familiar=$state(50),fresh=$state(30),rediscovery=$state(20),cap=$state(2),recent=$state(30),seed=$state('atlas-1'),asOf=$state('');
 let snapshot=$state<{id:string;revision:number;opts:MixOptions;uris:string[]}|null>(null);
 let raw=$state<MixResult|null>(null),pending=$state(false),saving=$state(false),error=$state(''),notice=$state('');
 let generation=0;
 let data=$derived($locale.localize(raw));
 let opts=$derived<MixOptions>({count,familiarPct:familiar,newPct:fresh,rediscoveryPct:rediscovery,artistCap:cap,recentDays:recent,seed,...(asOf?{asOf}:{})});
 let total=$derived(familiar+fresh+rediscovery);
 let valid=$derived(Number.isInteger(count)&&count>=10&&count<=100&&[familiar,fresh,rediscovery].every(x=>Number.isInteger(x)&&x>=0&&x<=100)&&total===100&&Number.isInteger(cap)&&cap>=1&&cap<=10&&Number.isInteger(recent)&&recent>=0&&recent<=365&&seed.trim().length>0&&seed.length<=64&&validDate(asOf));
 let changed=$derived(Boolean(snapshot&&JSON.stringify(opts)!==JSON.stringify(snapshot.opts)));
 let canSave=$derived(Boolean(!pending&&!saving&&valid&&!changed&&snapshot?.id===profileId&&snapshot?.revision===refreshId&&snapshot?.uris.length&&raw));
 let scope='';
 $effect(()=>{const key=JSON.stringify([profileId,refreshId]);if(key!==scope){scope=key;untrack(()=>{generation++;raw=null;snapshot=null;pending=false;saving=false;error='';notice='';});}});
 onDestroy(()=>{generation++;});
 function preset(mode:string){if(mode==='favorite'){familiar=80;fresh=10;rediscovery=10;}else if(mode==='explore'){familiar=20;fresh=60;rediscovery=20;}else{familiar=50;fresh=30;rediscovery=20;}}
 function reseed(){seed=crypto.randomUUID().slice(0,16);}
 async function generate(){if(!valid||!profileId||pending||saving)return;const id=profileId,revision=refreshId,options={...opts},g=++generation;pending=true;error='';notice='';raw=null;snapshot=null;
 try{const value=await query(id,'mix',options as unknown as Record<string,unknown>) as MixResult;if(g!==generation||id!==profileId||revision!==refreshId)return;
 const rows=value.rows??[];const uris=rows.map(r=>r.uri).filter(canonicalTrack);if(uris.length!==rows.length||uris.length>100||new Set(uris).size!==uris.length)throw Error('invalid mix');
 raw=value;snapshot={id,revision,opts:options,uris};}
 catch(e){if(g===generation)error=errorMessageKey(e);}
 finally{if(g===generation)pending=false;}}
 async function save(format:'csv'|'uris'){if(!canSave||!snapshot)return;const current=snapshot,g=generation;saving=true;notice='';error='';
 try{const saved=await saveMix(current.id,current.opts as unknown as Record<string,unknown>,format,current.uris);if(g===generation)notice=saved?.saved?'ui.next.mix.saved':'ui.next.mix.cancelled';}
 catch(e){if(g===generation)error=errorMessageKey(e);}
 finally{if(g===generation)saving=false;}}
</script>
<section class="panel insight-panel">
 <div class="insight-head"><div><h2>{$locale.t('ui.next.mix.setup')}</h2><p class="subtle">{$locale.t('ui.next.mix.desc')}</p></div></div>
 <form class="next-form" onsubmit={e=>{e.preventDefault();void generate();}}>
  <div class="mix-presets"><strong>{$locale.t('ui.next.mix.preset')}</strong><div class="segmented wrap"><button type="button" onclick={()=>preset('balanced')}>{$locale.t('ui.next.mix.balanced')}</button><button type="button" onclick={()=>preset('favorite')}>{$locale.t('ui.next.mix.favorite')}</button><button type="button" onclick={()=>preset('explore')}>{$locale.t('ui.next.mix.explore')}</button></div></div>
  <label class="insight-field">{$locale.t('ui.next.mix.count')}<input type="number" min="10" max="100" step="1" bind:value={count}/></label>
  <div class="mix-alloc">
   <label class="insight-field">{$locale.t('ui.next.mix.familiar')} (%)<input type="number" min="0" max="100" step="1" bind:value={familiar}/></label>
   <label class="insight-field">{$locale.t('ui.next.mix.new')} (%)<input type="number" min="0" max="100" step="1" bind:value={fresh}/></label>
   <label class="insight-field">{$locale.t('ui.next.mix.rediscovery')} (%)<input type="number" min="0" max="100" step="1" bind:value={rediscovery}/></label>
   <div class="mix-progress allocation" aria-label={$locale.t('ui.next.mix.total',{total})}><span style:width={Math.max(0,familiar||0)+'%'}></span><span style:width={Math.max(0,fresh||0)+'%'}></span><span style:width={Math.max(0,rediscovery||0)+'%'}></span></div><p class:warning={!valid} class="subtle">{$locale.t('ui.next.mix.total',{total:Number.isFinite(total)?total:0})}</p>
  </div>
  <label class="insight-field">{$locale.t('ui.next.mix.cap')}<input type="number" min="1" max="10" step="1" bind:value={cap}/></label>
  <label class="insight-field">{$locale.t('ui.next.mix.recent')}<input type="number" min="0" max="365" step="1" bind:value={recent}/></label>
  <label class="insight-field">{$locale.t('ui.next.mix.reference')}<input type="date" bind:value={asOf}/></label>
  <label class="insight-field">{$locale.t('ui.next.mix.seed')}<input id="mix-seed" aria-label={$locale.t('ui.next.mix.seed')} maxlength="64" bind:value={seed}/></label><button type="button" class="outline-button" onclick={reseed}>{$locale.t('ui.next.mix.seed.new')}</button>
  <button class="primary-button" type="submit" disabled={!valid||pending||saving}><Icon name="refresh" size={16}/>{$locale.t('ui.next.mix.generate')}</button>
 </form>
 {#if !valid}<p class="notice">{$locale.t('ui.next.mix.invalid')}</p>{/if}
 {#if asOf}<p class="subtle">{$locale.t('ui.next.mix.historical')}</p>{/if}
</section>
{#if pending}<div class="panel loading-panel" role="status"><span class="spinner"></span>{$locale.t('ui.next.common.loading')}</div>{/if}
{#if error}<p class="notice" role="alert">{$locale.text(error)}</p>{/if}
{#if notice}<p class="notice" role="status">{$locale.t(notice)}</p>{/if}
{#if data?.mix}
 <section class="panel insight-panel">
  <div class="insight-head"><div><h2>{$locale.t('ui.next.mix.result')}</h2><p class="subtle">{data.mix.reference?$locale.date(data.mix.reference):''} · {data.mix.seed??''}</p></div><span class="count-pill">{shownCount(data.rows?.length??0)}</span></div>
  <div class="insight-grid three">{#each buckets as bucket}<article class="insight-tile"><div class="eyebrow">{$locale.t('ui.next.mix.'+bucket)}</div><strong class="insight-value">{shownCount(data.mix.actual[bucket])} / {shownCount(data.mix.requested[bucket])}</strong><div class="mix-progress"><span style:width={(data.mix.requested[bucket]>0?Math.min(100,100*data.mix.actual[bucket]/data.mix.requested[bucket]):0)+'%'}></span></div><p class="subtle">{$locale.t('ui.next.mix.shortfall')} {shownCount(data.mix.shortfall[bucket])}</p></article>{/each}</div>
  {#if buckets.some(k=>data?.mix?.shortfall[k])}<p class="notice">{$locale.t('ui.next.mix.shortfall.desc')}</p>{/if}
  {#if changed}<p class="notice" role="status">{$locale.t('ui.next.mix.changed')}</p>{/if}
  <div class="mix-save"><button class="outline-button" disabled={!canSave} onclick={()=>save('csv')}><Icon name="download" size={16}/>{$locale.t('ui.next.mix.saveCsv')}</button><button class="outline-button" disabled={!canSave} onclick={()=>save('uris')}><Icon name="download" size={16}/>{$locale.t('ui.next.mix.saveUris')}</button></div>
  <p class="subtle">{$locale.t('ui.next.mix.save.note')}</p>
 </section>
 <Stats items={data.summary??[]}/>
 <section class="panel">{#if data.rows?.length}<DataTable columns={data.columns??[]} rows={data.rows} tracks {onDetail} {onError}/>{:else}<Empty icon="discover" title={$locale.t('ui.next.common.empty')} text={$locale.t('ui.next.mix.shortfall.desc')}/>{/if}</section>
 <InsightNote note={data.note??''}/>
{/if}
