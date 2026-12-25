<script lang="ts">
 import {onDestroy,untrack} from 'svelte';
 import {locale} from './i18n';
 import {ScopedQuery} from './scopedQuery.svelte';
 import {dateText,periodText,shownCount,shownDuration,measured,statusKey,safePage,type InsightProps,type TimeResult,type ComparedPeriod,type TrendBucket} from './advanced';
 import Stats from './Stats.svelte';
 import DataTable from './DataTable.svelte';
 import Empty from './Empty.svelte';
 import Icon from './Icon.svelte';
 import InsightState from './InsightState.svelte';
 import InsightPager from './InsightPager.svelte';
 import InsightNote from './InsightNote.svelte';
 import {validDate} from './model';
 let {profileId,from,to,media,refreshId,onDetail,onPeriod,onError}:InsightProps=$props();
 const resource=new ScopedQuery<TimeResult>();
 let data=$derived($locale.localize(resource.raw));
 let preset=$state<'last_year_week'|'previous_period'|'custom'>(untrack(()=>from&&to?'previous_period':'last_year_week'));
 let aFrom=$state(untrack(()=>from)),aTo=$state(untrack(()=>to)),bFrom=$state(''),bTo=$state(''),anchor=$state('');
 let group=$state('track'),metric=$state('time'),grain=$state('auto'),kind=$state(untrack(()=>media));
 let committed=$state<Record<string,unknown>>(untrack(()=>from&&to?{preset:'previous_period',from,to}:{preset:'last_year_week'}));
 let offset=$state(0);
 let controlError=$state(false);
 let queryString='';
 let page=$derived(safePage(data));
 let max=$derived(Math.max(0,...[...(data?.trendA??[]),...(data?.trendB??[])].map(r=>measured(r.ms)?r.ms:0)));
 const metrics=[['ms','ui.app.132'],['plays','ui.app.131'],['plays30','ui.detail-dialog.025'],['days','ui.next.common.activeDays'],['uniqueTracks','ui.next.time.uniqueTracks'],['uniqueArtists','ui.next.time.uniqueArtists'],['msPerCalendarDay','ui.next.time.calendarAverage'],['msPerCoveredDay','ui.next.time.coveredAverage'],['msPerActiveDay','ui.next.time.activeAverage']];
 $effect(()=>{
  const args={...committed,group,metric,grain,...(kind?{media:kind}:{}),offset,limit:40},id=profileId,revision=refreshId;
  const signature=JSON.stringify([id,revision,committed,group,metric,grain,kind]);const changed=signature!==queryString;
  if(changed){queryString=signature;untrack(()=>offset=0);args.offset=0;}
  untrack(()=>void resource.load(id,'time_machine',args,true));
 });
 onDestroy(()=>resource.stop());
 function pairOk(a:string,b:string){return Boolean(a&&b&&validDate(a)&&validDate(b)&&a<=b);}
 function compare(){
  controlError=false;
  if(anchor&&!validDate(anchor)){controlError=true;return;}
  if(preset==='custom'){
   if(!pairOk(aFrom,aTo)||!pairOk(bFrom,bTo)){controlError=true;return;}
   committed={preset,from:aFrom,to:aTo,compareFrom:bFrom,compareTo:bTo};
  }else if(preset==='previous_period'){
   if((aFrom||aTo)&&!pairOk(aFrom,aTo)){controlError=true;return;}
   committed={preset,...(aFrom&&aTo?{from:aFrom,to:aTo}:{}),...(anchor?{anchorDate:anchor}:{})};
  }else committed={preset,...(anchor?{anchorDate:anchor}:{})};
  offset=0;
 }
 function setPreset(v:string){preset=v as typeof preset;controlError=false;if(preset!=='last_year_week'){aFrom ||= data?.periodA?.from??'';aTo ||=data?.periodA?.to??'';}if(preset==='custom'){bFrom ||=data?.periodB?.from??'';bTo ||=data?.periodB?.to??'';}}
 function trendTitle(row:TrendBucket){return periodText($locale,row)+' · '+$locale.t(statusKey(row.status))+' · '+shownDuration(row.ms);}
 function trendHeight(row:TrendBucket){return measured(row.ms)&&max>0&&row.ms>0?Math.max(3,row.ms/max*100):0;}
 function value(p:ComparedPeriod,key:string){const v=p.stats[key];return key.toLowerCase().includes('ms')?shownDuration(v):shownCount(v);}
</script>
<section class="panel insight-panel">
 <div class="insight-head"><div><h2>{$locale.t('ui.next.time.controls')}</h2><p class="subtle">{$locale.t('ui.next.time.anchor.desc')}</p></div></div>
 <form class="next-form" onsubmit={e=>{e.preventDefault();compare();}}>
  <label class="insight-field">{$locale.t('ui.next.time.preset')}<select id="time-preset" aria-label={$locale.t('ui.next.time.preset')} value={preset} onchange={e=>setPreset(e.currentTarget.value)}><option value="last_year_week">{$locale.t('ui.next.time.lastYear')}</option><option value="previous_period">{$locale.t('ui.next.time.previous')}</option><option value="custom">{$locale.t('ui.next.time.custom')}</option></select></label>
  {#if preset!=='custom'}<label class="insight-field">{$locale.t('ui.next.time.anchor')}<input type="date" bind:value={anchor}/></label>{/if}
  {#if preset!=='last_year_week'}<fieldset class="insight-dates"><legend>{$locale.t('ui.next.time.a')}</legend><label>{$locale.t('ui.app.117')}<input type="date" bind:value={aFrom}/></label><label>{$locale.t('ui.app.118')}<input type="date" bind:value={aTo}/></label></fieldset>{/if}
  {#if preset==='custom'}<fieldset class="insight-dates"><legend>{$locale.t('ui.next.time.b')}</legend><label>{$locale.t('ui.app.117')}<input type="date" bind:value={bFrom}/></label><label>{$locale.t('ui.app.118')}<input type="date" bind:value={bTo}/></label></fieldset>{/if}
  <label class="insight-field">{$locale.t('ui.app.119')}<select id="time-media" aria-label={$locale.t('ui.app.119')} bind:value={kind}><option value="">{$locale.t('ui.app.120')}</option><option value="music">{$locale.t('ui.app.121')}</option><option value="podcast">{$locale.t('ui.app.122')}</option><option value="audiobook">{$locale.t('ui.app.123')}</option><option value="video">{$locale.t('ui.app.124')}</option><option value="unknown">{$locale.t('ui.app.125')}</option></select></label>
  <button type="submit" class="primary-button" disabled={resource.pending}><Icon name="refresh" size={16}/>{$locale.t('ui.next.time.compare')}</button>
  {#if controlError}<p class="error-text" role="alert">{$locale.t('ui.next.time.invalid')}</p>{/if}
 </form>
</section>
<InsightState {data} pending={resource.pending} error={resource.error} retry={()=>resource.retry()}/>
{#if data}
 {#if data.periodA&&data.periodB}
  <div class="insight-grid two difference-periods">
   {#each [{label:'ui.next.time.a',value:data.periodA},{label:'ui.next.time.b',value:data.periodB}] as item}
    <section class="panel insight-panel period-card"><span class="eyebrow">{$locale.t(item.label)}</span><h2>{periodText($locale,item.value)}</h2><span class="chip" data-coverage={item.value.coverageStatus}>{String(item.value.coverageLabel??$locale.t(item.value.coverageStatus==='outside'?'ui.next.common.outside':item.value.coverageStatus==='partial'?'ui.next.common.partial':'ui.next.common.observed'))}</span><p class="subtle">{$locale.t('ui.next.time.covered')} · {shownCount(item.value.coveredDays)} / {shownCount(item.value.calendarDays)}</p>
     <div class="insight-metrics three">{#each metrics as [key,label]}<div><small>{$locale.t(label)}</small><strong>{value(item.value,key)}</strong></div>{/each}</div>
     {#if onPeriod}<button class="outline-button compact" onclick={()=>onPeriod?.({from:item.value.from,to:item.value.to,media:kind})}>{$locale.t('ui.next.common.history')}<Icon name="chevron" size={14}/></button>{/if}
    </section>
   {/each}
  </div>
  {#if data.overlapDays}<p class="notice"><Icon name="info" size={16}/>{$locale.t('ui.next.time.overlap',{count:data.overlapDays})}</p>{/if}
  {#if data.alignmentAdjusted}<p class="notice"><Icon name="info" size={16}/>{$locale.t('ui.next.time.adjusted')}</p>{/if}
 {/if}
 <Stats items={data.summary??[]}/>
 <section class="panel insight-panel">
  <div class="insight-head"><div><h2>{$locale.t('ui.next.time.trend')}</h2><p class="subtle">{$locale.t('ui.app.132')} · {shownDuration(max)}</p></div><label class="insight-field">{$locale.t('ui.timeline-explorer.035')}<select id="time-grain" aria-label={$locale.t('ui.timeline-explorer.035')} bind:value={grain}><option value="auto">{$locale.t('ui.timeline-explorer.036')}</option><option value="week">{$locale.t('ui.app.144')}</option><option value="month">{$locale.t('ui.app.145')}</option></select></label></div>
  {#each [{key:'ui.next.time.a',rows:data.trendA??[]},{key:'ui.next.time.b',rows:data.trendB??[]}] as part}
   {#if part.rows.length}<div class="time-trend"><strong>{$locale.t(part.key)}</strong><!-- svelte-ignore a11y_no_noninteractive_tabindex --><div class="time-trend-scroll" role="region" aria-label={$locale.t(part.key)} tabindex="0"><div class="time-bars" style:grid-template-columns={'repeat('+part.rows.length+',minmax(33px,1fr))'}>
    {#each part.rows as row}<button type="button" class="time-bar" data-status={row.status??'known'} aria-label={trendTitle(row)} title={trendTitle(row)} disabled={!onPeriod} onclick={()=>onPeriod?.({from:row.from,to:row.to,media:kind})}><span class="time-bar-track"><i style:height={trendHeight(row)+'%'}></i></span><small title={$locale.date(row.key)}>{row.key.length===10?row.key.slice(5):row.key}</small></button>{/each}
   </div></div></div>{/if}
  {/each}
  <div class="heat-legend">{#each ['known','partial','unknown','empty','outside'] as state}<span><i class="heat-swatch" data-status={state}></i>{$locale.t(statusKey(state))}</span>{/each}</div>
  <details class="tech-values"><summary>{$locale.t('ui.next.common.showDetails')}</summary><div class="table-scroll"><table><thead><tr><th>{$locale.t('ui.app.102')}</th><th>{$locale.t('ui.next.common.displayRange')}</th><th>{$locale.t('ui.app.132')}</th><th>{$locale.t('ui.app.131')}</th><th>{$locale.t('ui.next.common.missing')}</th></tr></thead><tbody>{#each [{key:'ui.next.time.a',rows:data.trendA??[]},{key:'ui.next.time.b',rows:data.trendB??[]}] as part}{#each part.rows as row}<tr><td>{$locale.t(part.key)}</td><td>{periodText($locale,row)}</td><td>{shownDuration(row.ms)}</td><td>{shownCount(row.plays)}</td><td>{shownCount(row.missing)}</td></tr>{/each}{/each}</tbody></table></div></details>
 </section>
 <section class="panel insight-panel"><div class="insight-head"><div><h2>{$locale.t('ui.next.time.rankings')}</h2><p class="subtle">{$locale.t('ui.next.time.rankings.desc')}</p></div><div class="insight-actions"><label class="insight-field">{$locale.t('ui.app.126')}<select id="time-group" aria-label={$locale.t('ui.app.126')} bind:value={group}><option value="track">{$locale.t('ui.app.127')}</option><option value="artist">{$locale.t('ui.app.128')}</option><option value="album">{$locale.t('ui.app.129')}</option></select></label><label class="insight-field">{$locale.t('ui.next.time.rank.metric')}<select id="time-metric" aria-label={$locale.t('ui.next.time.rank.metric')} bind:value={metric}><option value="time">{$locale.t('ui.app.132')}</option><option value="plays">{$locale.t('ui.app.131')}</option><option value="plays30">{$locale.t('ui.detail-dialog.025')}</option></select></label></div></div>
 {#if data.changes}<div class="insight-metrics four">{#each ['new','continued','out','unobserved'] as state}<div><small>{$locale.t('ui.next.time.status.'+state)}</small><strong>{shownCount(data.changes[state])}</strong></div>{/each}</div>{/if}
 {#if data.rows?.length}<InsightPager {...page} pending={resource.pending} onPage={n=>offset=n}/><DataTable rows={data.rows} columns={data.columns??[]} tracks={group==='track'} onDetail={(target,row,trigger)=>{const p=row.rankA!=null?data?.periodA:data?.periodB;onDetail?.(target,row,trigger,p?{from:p.from,to:p.to,media:kind}:undefined);}} {onError}/><InsightPager {...page} pending={resource.pending} onPage={n=>offset=n}/>{:else}<Empty icon="history" title={$locale.t('ui.app.160')} text={$locale.t('ui.next.common.empty')}/>{/if}
 </section>
 <InsightNote note={data.note??''}/>
{/if}
