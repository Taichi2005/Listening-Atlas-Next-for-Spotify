<script lang="ts">
 import {onDestroy,untrack} from 'svelte';
 import {locale} from './i18n';
 import {ScopedQuery} from './scopedQuery.svelte';
 import {safePage,shownCount,type InsightProps,type PageResult} from './advanced';
 import Stats from './Stats.svelte';
 import DataTable from './DataTable.svelte';
 import Empty from './Empty.svelte';
 import InsightPager from './InsightPager.svelte';
 import InsightNote from './InsightNote.svelte';
 import InsightState from './InsightState.svelte';
 type Rate={eligible:number,hits:number,censored:number,value:number|null,identityIncomplete?:number};
 interface Retention extends Omit<PageResult,'coverage'>{coverage?:{from?:string,to?:string,first?:string,last?:string,knownPositive?:number,allPositive?:number,unknownPositive?:number,sourceLabel?:string},rates?:Record<string,Rate>,groups?:{channelLabel:string;priorLabel:string;count:number;played7:Rate;played30:Rate}[],knownPositive?:number,allPositive?:number}
 let {profileId,from,to,refreshId,onDetail,onError}:InsightProps=$props();
 const resource=new ScopedQuery<Retention>();
 let data=$derived($locale.localize(resource.raw));
 let section=$state<'discoveries'|'recommendations'|'returns'>('discoveries'),offset=$state(0);
 let scope='';
 $effect(()=>{
  const id=profileId,start=from,end=to,revision=refreshId,mode=section,off=offset;
  const key=JSON.stringify([id,start,end,revision,mode]);const changed=key!==scope;
  if(changed){scope=key;untrack(()=>offset=0);}
  untrack(()=>void resource.load(id,'retention',{section:mode,offset:changed?0:off,limit:40,...(start?{from:start}:{}),...(end?{to:end}:{})},true));
 });
 onDestroy(()=>resource.stop());

 let showData=$derived(data?{...data,coverage:data.coverage?{from:data.coverage.from??data.coverage.first??null,to:data.coverage.to??data.coverage.last??null}:undefined}:null);
 let page=$derived(safePage(showData)); const modes=['discoveries','recommendations','returns'] as const;
 const rateLabels:Record<string,string>={repeat30:'data.retention.rateRepeat30',repeat90:'data.retention.rateRepeat90',played7:'data.retention.ratePlayed7',played30:'data.retention.ratePlayed30'};
</script>
<section class="panel insight-panel">
 <div class="insight-head"><div><h2>{$locale.t('ui.next.retention.section')}</h2><p class="subtle">{$locale.t('ui.next.retention.'+section+'.desc')}</p></div></div>
 <div class="segmented wrap" role="group" aria-label={$locale.t('ui.next.retention.section')}>{#each modes as mode}<button class:active={section===mode} aria-pressed={section===mode} onclick={()=>{section=mode;offset=0;}}>{$locale.t('ui.next.retention.'+mode)}</button>{/each}</div>
</section>
<InsightState data={showData} pending={resource.pending} error={resource.error} retry={()=>resource.retry()}/>
{#if data}
 <Stats items={data.summary??[]}/>
 {#if data.rates&&Object.keys(data.rates).length}
 <section class="panel insight-panel">
  <h2>{$locale.t('ui.next.retention.coverage')}</h2>
  <p class="subtle">{$locale.t('ui.next.retention.unknown')}</p>
  <div class="insight-grid two">{#each Object.entries(data.rates) as [key,rate]}
   <article class="insight-tile">
    <div class="eyebrow">{$locale.t(rateLabels[key]??'ui.next.retention.unknown')}</div>
    <strong class="insight-value">{rate.value===null?'?':$locale.number(Math.round(rate.value*1000)/10)+'%'}</strong>
    <div class="mix-progress" role="img" aria-label={shownCount(rate.hits)+' / '+shownCount(rate.eligible)}><span style:width={(rate.value??0)*100+'%'}></span></div>
    <p class="subtle">{shownCount(rate.hits)} / {shownCount(rate.eligible)} · {$locale.t('ui.next.retention.censored',{count:shownCount(rate.censored)})}</p>
    {#if rate.identityIncomplete}<p class="subtle">{$locale.t('ui.next.retention.identityIncomplete',{count:shownCount(rate.identityIncomplete)})}</p>{/if}
   </article>
  {/each}</div>
 </section>{/if}
 {#if data.groups?.length}<details class="panel insight-panel"><summary><strong>{$locale.t('data.retention.channel')} × {$locale.t('data.retention.prior')}</strong></summary><p class="subtle">{$locale.t('data.retention.recNote')}</p><div class="table-scroll"><table><thead><tr><th>{$locale.t('data.retention.channel')}</th><th>{$locale.t('data.retention.prior')}</th><th>{$locale.t('data.retention.appearances')}</th><th>{$locale.t('data.retention.ratePlayed7')}</th><th>{$locale.t('data.retention.ratePlayed30')}</th></tr></thead><tbody>{#each data.groups as row}<tr><td>{row.channelLabel}</td><td>{row.priorLabel}</td><td>{shownCount(row.count)}</td>{#each [row.played7,row.played30] as rate}<td>{rate.value==null?'?':$locale.number(Math.round(rate.value*1000)/10)+'%'} · {shownCount(rate.hits)} / {shownCount(rate.eligible)}<div class="subtle">{$locale.t('ui.next.retention.censored',{count:shownCount(rate.censored)})}</div></td>{/each}</tr>{/each}</tbody></table></div></details>{/if}
 <section class="panel">
  <div class="results-head"><div><h2>{$locale.t('ui.next.retention.'+section)}</h2>{#if data.coverage}<p class="subtle">{$locale.t('ui.next.retention.idCounts',{known:shownCount(data.coverage.knownPositive??data.knownPositive),total:shownCount(data.coverage.allPositive??data.allPositive)})} · {data.coverage.sourceLabel??''}</p>{/if}</div></div>
  <InsightPager {...page} pending={resource.pending} onPage={v=>offset=v}/>
  {#if data.rows?.length}<DataTable columns={data.columns??[]} rows={data.rows} tracks={true} {onDetail} {onError}/>{:else}<Empty icon="discover" title={$locale.t('ui.next.common.empty')} text={$locale.t('ui.next.retention.'+section+'.desc')}/>{/if}
  <InsightPager {...page} pending={resource.pending} onPage={v=>offset=v}/>
 </section>
 <InsightNote note={data.note??''}/>
{/if}
