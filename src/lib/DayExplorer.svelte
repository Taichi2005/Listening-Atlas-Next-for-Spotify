<script lang="ts">
 import {onDestroy,onMount,tick,untrack} from 'svelte';
 import {locale,errorMessageKey} from './i18n';
 import {query} from './bridge';
 import {type DayQueryResult,type DayStats,countText,shownDuration,scopeFor,two,validDayResult,isTimeIndex} from './dayDetail';
 import type {DayRange} from './timeline';
 import type {DetailOpen} from './detail';
 import Icon from './Icon.svelte';
 import Empty from './Empty.svelte';
 import DaySlotChart from './DaySlotChart.svelte';
 import DayTable from './DayTable.svelte';
 import InsightPager from './InsightPager.svelte';
 import InsightNote from './InsightNote.svelte';
 interface Props{profileId:string;day:string;range:DayRange;filters:Record<string,unknown>;media:string;onBack:()=>void;onDetail?:DetailOpen}
 let {profileId,day,range,filters,media,onBack,onDetail}:Props=$props();
 let root=$state<HTMLElement>(),heading=$state<HTMLElement>();
 let hour=$state<number|null>(null),minute=$state<number|null>(null),minutesOpen=$state(false);
 let offset=$state(0),trackOffset=$state(0),sort=$state('oldest'),trackSort=$state('time');
 const trackLimit=40,limit=40;
 let raw=$state<DayQueryResult|null>(null),pending=$state(false),error=$state('');
 let seq=0,disposed=false,owner='';
 let latest:{id:string;day:string;hour:number|null;minute:number|null;opts:Record<string,unknown>}|null=null;
 let data=$derived($locale.localize(raw));
 let verified=$derived(data&&data.day===day&&(data.hour??null)===hour&&(data.minute??null)===minute?data:null);
 let minuteSlots=$derived(data&&(data.hour??null)===hour&&hour!==null?data.minutes??[]:[]);
 let scopeQ=$derived(typeof filters.q==='string'?filters.q:undefined);
 let crumbs=$derived(hour===null?$locale.t('ui.day.allDay'):minute===null?$locale.t('ui.day.hour',{hour:two(hour)}):$locale.t('ui.day.minute',{hour:two(hour),minute:two(minute)}));
 onMount(()=>{void tick().then(()=>heading?.focus({preventScroll:true}));});
 onDestroy(()=>{disposed=true;seq++;});
 $effect(()=>{
  const id=profileId,d=day,r={...range},base={...filters},h=hour,m=minute,o=offset,to=trackOffset,s=sort,ts=trackSort;
  const key=JSON.stringify([id,d,r,base]);
  if(key!==owner){
   owner=key;untrack(()=>{raw=null;hour=null;minute=null;offset=0;trackOffset=0;minutesOpen=false;});
   // Initial query always starts at the whole selected day.
   untrack(()=>void load(id,d,null,null,{...base,day:d,rangeFrom:r.from,rangeTo:r.to,offset:0,limit,trackOffset:0,trackLimit,sort:s,trackSort:ts}));
  }else untrack(()=>void load(id,d,h,m,{...base,day:d,rangeFrom:r.from,rangeTo:r.to,...(h!==null?{hour:h}:{}),...(m!==null?{minute:m}:{}),offset:o,limit,trackOffset:to,trackLimit,sort:s,trackSort:ts}));
 });
 async function load(id:string,d:string,h:number|null,m:number|null,opts:Record<string,unknown>){
  const request=++seq;pending=true;error='';latest={id,day:d,hour:h,minute:m,opts};
  try{const response=await query(id,'day_detail',opts);if(disposed||request!==seq||id!==profileId||d!==day)return;
   if(!validDayResult(response,d,h,m))throw Error('Invalid day_detail');
   raw=response;
  }catch(e){if(!disposed&&request===seq)error=errorMessageKey(e);}
  finally{if(!disposed&&request===seq)pending=false;}
 }
 function retry(){if(latest)void load(latest.id,latest.day,latest.hour,latest.minute,latest.opts);}
 function setHour(value:number|null){if(value!==null&&!isTimeIndex(value,23))return;hour=value;minute=null;offset=0;trackOffset=0;if(value===null)minutesOpen=false;}
 function setMinute(value:number){if(hour===null||!isTimeIndex(value,59))return;minute=value;offset=0;trackOffset=0;minutesOpen=true;}
 async function stepBack(){if(minute!==null){minute=null;offset=0;trackOffset=0;await tick();root?.querySelector<HTMLButtonElement>('.day-hour-selected')?.focus({preventScroll:true});}else if(hour!==null){setHour(null);await tick();root?.querySelector<HTMLButtonElement>('.day-whole')?.focus({preventScroll:true});}else onBack();}
 function escape(e:KeyboardEvent){if(e.key!=='Escape'||document.querySelector('dialog[open]')||!root?.contains(document.activeElement)||['INPUT','SELECT','TEXTAREA'].includes(document.activeElement?.tagName??''))return;e.preventDefault();void stepBack();}
 const metrics=[['ms','ui.day.duration'],['plays','ui.day.positive'],['events','ui.day.records'],['zero','ui.day.zero'],['missing','ui.day.unknown']] as const;
 function metricValue(stats:DayStats,key:typeof metrics[number][0]){return key==='ms'?shownDuration(stats.ms):countText($locale,stats[key]);}
</script>
<svelte:window onkeydown={escape}/>
<section class="day-explorer" bind:this={root} aria-label={$locale.t('ui.day.heading')} data-day={day}>
 <section class="panel day-intro">
  <div class="day-crumbs" aria-label={$locale.t('ui.day.scope')}>
   <button class="outline-button compact day-back" onclick={onBack}><Icon name="left" size={16}/>{$locale.t('ui.day.back')}</button>
   <Icon name="chevron" size={14}/><button class="text-button day-whole" aria-current={hour===null?'location':undefined} onclick={()=>setHour(null)}>{$locale.date(day)} · {$locale.t('ui.day.allDay')}</button>
   {#if hour!==null}<Icon name="chevron" size={14}/><button class="text-button day-hour-selected" aria-current={minute===null?'location':undefined} onclick={()=>setHour(hour)}>{$locale.t('ui.day.hour',{hour:two(hour)})}</button>{/if}
   {#if minute!==null&&hour!==null}<Icon name="chevron" size={14}/><strong aria-current="location">{$locale.t('ui.day.minute',{hour:two(hour),minute:two(minute)})}</strong>{/if}
  </div>
  <div class="day-title"><div><span class="eyebrow">DAY / JST</span><h2 id="day-detail-title" tabindex="-1" bind:this={heading}>{$locale.t('ui.day.heading')} · {$locale.date(day)}</h2><p class="subtle">{$locale.t('ui.day.fromOverview')}: {$locale.date(range.from)} — {$locale.date(range.to)} JST</p></div><span class="chip">{crumbs}</span></div>
  <p class="subtle"><Icon name="info" size={15}/> {$locale.t('ui.day.clockNote')}</p>
 </section>
 {#if pending&&!data}<div class="panel loading-panel" role="status"><span class="spinner"></span>{$locale.t('ui.day.loading')}</div>{/if}
 {#if error}<section class="notice" role="alert"><Icon name="info" size={17}/><span>{$locale.text(error)}</span><button class="outline-button compact" onclick={retry}>{$locale.t('ui.app.016')}</button></section>{/if}
 {#if data}
  <section class="panel day-chart-panel">
   <div class="day-chart-controls"><button class="outline-button compact" class:chosen={hour===null} aria-pressed={hour===null} onclick={()=>setHour(null)}>{$locale.t('ui.day.allDay')}</button></div>
   <DaySlotChart slots={data.hours} selected={hour} pending={pending} onSelect={i=>setHour(i)}/>
   {#if hour!==null}
    <details class="day-minute-details" bind:open={minutesOpen}><summary>{$locale.t('ui.day.minuteChart')} · {$locale.t('ui.day.hour',{hour:two(hour)})}</summary>
      {#if minuteSlots.length}<DaySlotChart slots={minuteSlots} minuteMode={true} selected={minute} {pending} onSelect={i=>setMinute(i)}/>{:else if pending}<p class="subtle" role="status">{$locale.t('ui.day.updating')}</p>{/if}
      {#if minute!==null}<button class="outline-button compact" onclick={()=>setHour(hour)}><Icon name="left" size={14}/>{$locale.t('ui.day.hour',{hour:two(hour)})}</button>{/if}
    </details>
   {/if}
  </section>
  <section class="panel day-totals"><h3>{$locale.t('ui.day.dayTotal')}</h3>
   <div class="day-stat-grid">{#each metrics as [key,label]}<article class="insight-tile"><small>{$locale.t(label)}</small><strong class="insight-value">{metricValue(data.dayStats,key)}</strong>{#if key==='ms'&&typeof data.dayStats.ms==='number'}<small>{$locale.number(data.dayStats.ms)} ms</small>{/if}</article>{/each}</div>
   {#if data.coverageTime?.firstAt&&data.coverageTime?.lastAt}<p class="subtle">{$locale.t('ui.day.coverage')}: {$locale.date(data.coverageTime.firstAt)} — {$locale.date(data.coverageTime.lastAt)} JST</p>{:else if data.coverage?.from&&data.coverage?.to}<p class="subtle">{$locale.t('ui.day.coverage')}: {$locale.date(data.coverage.from)} — {$locale.date(data.coverage.to)} JST</p>{/if}
  </section>
 {/if}
 {#if pending&&data}<div class="timeline-loading" role="status"><span class="spinner"></span>{$locale.t('ui.day.updating')}</div>{/if}
 {#if verified}
  <section class="panel day-current">
   <div class="insight-head"><div><span class="eyebrow">{$locale.t('ui.day.scope')}</span><h3>{crumbs}</h3><p class="day-exact-window">{$locale.date(verified.selection.fromAt)} — {$locale.date(verified.selection.toAtExclusive)} <span class="subtle">{$locale.t('ui.day.halfOpen')}</span></p></div></div>
   {#if hour!==null}<div class="day-stat-grid">{#each metrics as [key,label]}<article class="insight-tile"><small>{$locale.t(label)}</small><strong class="insight-value">{metricValue(verified.stats,key)}</strong>{#if key==='ms'&&typeof verified.stats.ms==='number'}<small>{$locale.number(verified.stats.ms)} ms</small>{/if}</article>{/each}</div>{/if}
  </section>
  <section class="panel day-list-panel" aria-label={$locale.t('ui.day.trackList')}>
   <div class="insight-head"><div><h3>{$locale.t('ui.day.trackList')}</h3><p class="subtle">{$locale.t('ui.day.trackHint')}</p></div><label class="insight-field" for="day-track-sort">{$locale.t('ui.day.sort')}<select id="day-track-sort" bind:value={trackSort} onchange={()=>trackOffset=0}><option value="time">{$locale.t('ui.day.timeSort')}</option><option value="plays">{$locale.t('ui.day.playsSort')}</option><option value="oldest">{$locale.t('ui.day.oldest')}</option><option value="newest">{$locale.t('ui.day.newest')}</option></select></label></div>
   <InsightPager offset={verified.trackOffset} total={verified.trackTotal} limit={verified.trackLimit} {pending} onPage={v=>trackOffset=v}/>
   {#if verified.tracks.length}<DayTable rows={verified.tracks} scope={scopeFor(verified,media,scopeQ)} {onDetail} {pending}/>{:else}<p class="subtle">{$locale.t('ui.day.noTracks')}</p>{/if}
   <InsightPager offset={verified.trackOffset} total={verified.trackTotal} limit={verified.trackLimit} {pending} onPage={v=>trackOffset=v}/>
  </section>
  <section class="panel day-list-panel" aria-label={$locale.t('ui.day.recordList')}>
   <div class="insight-head"><div><h3>{$locale.t('ui.day.recordList')}</h3><p class="subtle">{$locale.t('ui.day.recordHint')}</p></div><label class="insight-field" for="day-record-sort">{$locale.t('ui.day.sort')}<select id="day-record-sort" bind:value={sort} onchange={()=>offset=0}><option value="oldest">{$locale.t('ui.day.oldest')}</option><option value="newest">{$locale.t('ui.day.newest')}</option><option value="longest">{$locale.t('ui.day.longest')}</option></select></label></div>
   <InsightPager offset={verified.offset} total={verified.total} limit={verified.limit} {pending} onPage={v=>offset=v}/>
   {#if verified.rows.length}<DayTable rows={verified.rows} records scope={scopeFor(verified,media,scopeQ)} {onDetail} {pending}/>{:else}<p class="subtle">{$locale.t('ui.day.noRecords')}</p>{/if}
   <InsightPager offset={verified.offset} total={verified.total} limit={verified.limit} {pending} onPage={v=>offset=v}/>
  </section>
  <InsightNote note={verified.note}/>
 {/if}
</section>
