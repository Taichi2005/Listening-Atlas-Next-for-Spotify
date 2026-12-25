<script lang="ts">
 import {onDestroy,untrack,tick} from 'svelte';
 import {locale} from './i18n';
 import {ScopedQuery} from './scopedQuery.svelte';
 import {dateText,periodText,shownCount,shownDuration,measured,statusKey,dateOnly,safePage,type InsightProps,type HabitResult,type HeatCell,type CalendarDay} from './advanced';
 import Stats from './Stats.svelte';
 import Icon from './Icon.svelte';
 import InsightState from './InsightState.svelte';
 import InsightPager from './InsightPager.svelte';
 import InsightNote from './InsightNote.svelte';
 import {formatCell} from './model';
 let {profileId,from,to,media,refreshId,onPeriod}:InsightProps=$props();
 const resource=new ScopedQuery<HabitResult>();
 let data=$derived($locale.localize(resource.raw));
 let metric=$state<'ms'|'plays'>('ms'),gap=$state(30);
 let offset=$state(0),calendarOffset=$state<number|undefined>(undefined);
 const calendarLimit=91,sessionLimit=25;
 let previousScope='';
 const weekdays=['mon','tue','wed','thu','fri','sat','sun'];
 let selected=$state(0),selectedDay=$state('');
 let heatElement=$state<HTMLDivElement>();
 let heatCells=$derived.by(()=>{
  const map=new Map((data?.heatmap??[]).map(p=>[p.weekday*24+p.hour,p]));
  return Array.from({length:168},(_,i)=>map.get(i)??{weekday:Math.floor(i/24),hour:i%24,status:'outside',events:0,plays:0,ms:null});
 });
 let max=$derived(Math.max(0,...heatCells.map(c=>c.status==='outside'||c.status==='empty'?0:measured(c[metric])?c[metric] as number:0)));
 let selectedCell=$derived(heatCells[selected]);
 let calendar=$derived(data?.calendar??[]);
 let day=$derived(calendar.find(d=>d.day===selectedDay)??calendar.at(-1));
 let calMax=$derived(Math.max(0,...calendar.map(d=>measured(d.ms)?d.ms:0)));
 let sessionPage=$derived(safePage(data,sessionLimit));
 const groupLabels:Record<string,string>={media:'ui.app.119',platform:'ui.detail-dialog.006',reasonStart:'ui.detail-dialog.007',reasonEnd:'ui.detail-dialog.008',skipped:'ui.detail-dialog.009',shuffle:'ui.detail-dialog.010',offline:'ui.detail-dialog.011'};
 $effect(()=>{
  const id=profileId,start=from,end=to,kind=media,revision=refreshId,g=gap,off=offset,co=calendarOffset;
  const scope=JSON.stringify([id,start,end,kind,revision,g]); const changed=scope!==previousScope;
  if(changed){previousScope=scope;untrack(()=>{offset=0;calendarOffset=undefined;selected=0;selectedDay='';});}
  const opts={...(start?{from:start}:{}),...(end?{to:end}:{}),...(kind?{media:kind}:{}),sessionGapMinutes:g,offset:changed?0:off,limit:sessionLimit,calendarLimit,...(!changed&&co!==undefined?{calendarOffset:co}:{})};
  untrack(()=>void resource.load(id,'habits',opts,true));
 });
 onDestroy(()=>resource.stop());
 function cellTitle(cell:HeatCell){return $locale.t('ui.next.habits.heatmap.cell',{weekday:$locale.t('ui.next.habits.'+weekdays[cell.weekday]),hour:String(cell.hour).padStart(2,'0')})+' · '+$locale.t(statusKey(cell.status))+' · '+(metric==='ms'?shownDuration(cell.ms):shownCount(cell.plays));}
 function weight(cell:HeatCell|CalendarDay,m:'ms'|'plays',total:number){const value=cell[m];return measured(value)&&total>0&&value>0?0.14+0.86*Math.sqrt(Math.min(1,value/total)):0;}
 async function heatKey(e:KeyboardEvent,i:number){
  let next=i; if(e.key==='ArrowLeft')next=i-1;else if(e.key==='ArrowRight')next=i+1;else if(e.key==='ArrowUp')next=i-24;else if(e.key==='ArrowDown')next=i+24;else if(e.key==='Home')next=Math.floor(i/24)*24;else if(e.key==='End')next=Math.floor(i/24)*24+23;else return;
  e.preventDefault();selected=Math.max(0,Math.min(167,next));await tick();heatElement?.querySelector<HTMLButtonElement>('[data-heat-index="'+selected+'"]')?.focus();
 }
 function calPage(delta:number){const current=data?.calendarOffset??0;calendarOffset=Math.max(0,Math.min(Math.max(0,(data?.calendarTotal??0)-1),current+delta*calendarLimit));}
 function showSession(row:Record<string,unknown>){const first=dateOnly(row.firstAt),last=dateOnly(row.lastAt);if(first&&last)onPeriod?.({from:first,to:last});}
</script>
<InsightState {data} pending={resource.pending} error={resource.error} retry={()=>resource.retry()}/>
{#if data}
 <Stats items={data.summary??[]}/>
 {#if data.heatmap?.length}
  <section class="panel insight-panel" aria-label={$locale.t('ui.next.habits.heatmap')}>
   <div class="insight-head"><div><span class="eyebrow">RHYTHM / 24H</span><h2>{$locale.t('ui.next.habits.heatmap')}</h2><p class="subtle">{$locale.t('ui.next.habits.heatmap.desc')}</p></div><label class="insight-field">{$locale.t('ui.next.habits.heatmap.metric')}<select id="habit-metric" aria-label={$locale.t('ui.next.habits.heatmap.metric')} bind:value={metric}><option value="ms">{$locale.t('ui.app.132')}</option><option value="plays">{$locale.t('ui.app.131')}</option></select></label></div>
   <p class="subtle">{$locale.t('ui.next.habits.heatmap.hint')}</p>
   <!-- svelte-ignore a11y_no_noninteractive_tabindex --><div class="heat-scroll" role="region" aria-label={$locale.t('ui.next.habits.heatmap')} tabindex="0"><div class="habit-heatmap" bind:this={heatElement}>
    <span></span>{#each Array.from({length:24},(_,i)=>i) as hour}<span class="heat-hour">{String(hour).padStart(2,'0')}</span>{/each}
    {#each weekdays as name,w}<strong class="heat-weekday">{$locale.t('ui.next.habits.'+name)}</strong>
     {#each heatCells.slice(w*24,w*24+24) as cell,i}
      <button type="button" class="heat-cell" class:chosen={selected===w*24+i} data-status={cell.status??'known'} data-heat-index={w*24+i} style:--weight={weight(cell,metric,max)} title={cellTitle(cell)} aria-label={cellTitle(cell)} aria-pressed={selected===w*24+i} tabindex={selected===w*24+i?0:-1} onkeydown={e=>heatKey(e,w*24+i)} onclick={()=>selected=w*24+i}></button>
     {/each}
    {/each}</div></div>
   <div class="heat-legend" aria-label={$locale.t('ui.next.common.showDetails')}>{#each ['known','partial','unknown','empty','outside'] as state}<span><i class="heat-swatch" data-status={state}></i>{$locale.t(statusKey(state))}</span>{/each}</div>
   {#if selectedCell}<div class="insight-selected"><strong>{cellTitle(selectedCell)}</strong><div class="insight-mini-grid"><div><small>{$locale.t('ui.app.132')}</small><b>{shownDuration(selectedCell.ms)}</b></div><div><small>{$locale.t('ui.next.common.positive')}</small><b>{shownCount(selectedCell.plays)}</b></div><div><small>{$locale.t('ui.detail-dialog.032')}</small><b>{shownCount(selectedCell.events)}</b></div><div><small>{$locale.t('ui.next.common.missing')}</small><b>{shownCount(selectedCell.missing)}</b></div><div><small>{$locale.t('ui.next.common.zero')}</small><b>{shownCount(selectedCell.zero)}</b></div><div><small>{$locale.t('ui.next.habits.heatmap.eligible')}</small><b>{shownCount(selectedCell.eligibleSlots)}</b></div></div></div>{/if}
   <details class="tech-values"><summary>{$locale.t('ui.next.common.showDetails')}</summary><div class="table-scroll"><table><thead><tr><th>{$locale.t('ui.next.habits.heatmap')}</th><th>{$locale.t('ui.app.132')}</th><th>{$locale.t('ui.app.131')}</th><th>{$locale.t('ui.detail-dialog.032')}</th><th>{$locale.t('ui.next.common.missing')}</th><th>{$locale.t('ui.next.habits.heatmap.eligible')}</th></tr></thead><tbody>{#each heatCells as cell}<tr><td>{cellTitle(cell)}</td><td>{shownDuration(cell.ms)}</td><td>{shownCount(cell.plays)}</td><td>{shownCount(cell.events)}</td><td>{shownCount(cell.missing)}</td><td>{shownCount(cell.eligibleSlots)}</td></tr>{/each}</tbody></table></div></details>
  </section>
 {/if}
 {#if data.streak}<section class="panel insight-panel"><div class="insight-head"><div><h2>{$locale.t('ui.next.habits.streak')}</h2><p class="subtle">{$locale.t('ui.next.habits.streak.desc')}</p></div></div><div class="insight-metrics three">
  <div><small>{$locale.t('ui.next.habits.streak.longest')}</small><strong>{data.streak.longestDays==null?'—':$locale.t('ui.next.common.dayCount',{count:data.streak.longestDays})}</strong><span>{data.streak.longestFrom&&data.streak.longestTo?periodText($locale,{from:data.streak.longestFrom,to:data.streak.longestTo}):'—'}</span></div>
  <div><small>{$locale.t('ui.next.habits.streak.anchor')}</small><strong>{data.streak.currentDays==null?'—':$locale.t('ui.next.common.dayCount',{count:data.streak.currentDays})}</strong><span>{dateText($locale,data.streak.anchorDate)}</span></div>
  <div><small>{$locale.t('ui.next.habits.streak.last')}</small><strong>{dateText($locale,data.streak.lastPositiveDate)}</strong><span>{data.streak.lastStreakDays==null?'—':$locale.t('ui.next.common.dayCount',{count:data.streak.lastStreakDays})}</span></div>
 </div></section>{/if}
 {#if calendar.length}<section class="panel insight-panel"><div class="insight-head"><div><h2>{$locale.t('ui.next.habits.calendar')}</h2><p class="subtle">{$locale.t('ui.next.habits.calendar.desc')}</p></div><div class="insight-actions"><button class="outline-button compact" disabled={resource.pending||(data.calendarOffset??0)<=0} onclick={()=>calPage(-1)}><Icon name="left" size={14}/>{$locale.t('ui.app.172')}</button><button class="outline-button compact" disabled={resource.pending||(data.calendarOffset??0)+calendar.length>=(data.calendarTotal??0)} onclick={()=>calPage(1)}>{$locale.t('ui.app.174')}<Icon name="chevron" size={14}/></button></div></div>
  <p class="subtle">{$locale.t('ui.next.habits.calendar.page',{total:data.calendarTotal??calendar.length,first:(data.calendarOffset??0)+1,last:(data.calendarOffset??0)+calendar.length})}</p>
  <div class="calendar-grid">{#each calendar as item}<button class="calendar-cell" class:chosen={day?.day===item.day} data-status={item.status??'known'} style:--weight={weight(item,'ms',calMax)} aria-pressed={day?.day===item.day} title={$locale.date(item.day)+' · '+$locale.t(statusKey(item.status))+' · '+shownDuration(item.ms)} onclick={()=>selectedDay=item.day}><span>{$locale.date(item.day)}</span><b>{shownDuration(item.ms)}</b></button>{/each}</div>
  {#if day}<div class="insight-selected"><strong>{$locale.date(day.day)} · {$locale.t(statusKey(day.status))}</strong><div class="insight-mini-grid"><div><small>{$locale.t('ui.app.132')}</small><b>{shownDuration(day.ms)}</b></div><div><small>{$locale.t('ui.app.131')}</small><b>{shownCount(day.plays)}</b></div><div><small>{$locale.t('ui.next.common.missing')}</small><b>{shownCount(day.missing)}</b></div><div><small>{$locale.t('ui.next.common.zero')}</small><b>{shownCount(day.zero)}</b></div></div>{#if onPeriod}<button class="outline-button compact" onclick={()=>onPeriod?.({from:day!.day,to:day!.day})}>{$locale.t('ui.next.common.history')}<Icon name="chevron" size={14}/></button>{/if}</div>{/if}
 </section>{/if}
 <section class="panel insight-panel"><div class="insight-head"><div><h2>{$locale.t('ui.next.habits.sessions')}</h2><p class="subtle">{$locale.t('ui.next.habits.sessions.desc')}</p></div><label class="insight-field">{$locale.t('ui.next.habits.sessions.gap')}<select id="habit-gap" aria-label={$locale.t('ui.next.habits.sessions.gap')} bind:value={gap}>{#each [5,10,15,30,45,60,90,120,180,240] as n}<option value={n}>{$locale.number(n)}</option>{/each}</select></label></div>
 {#if data.sessions}<div class="insight-metrics three"><div><small>{$locale.t('ui.next.habits.sessions.count')}</small><strong>{shownCount(data.sessions.count)}</strong></div><div><small>{$locale.t('ui.next.habits.sessions.average')}</small><strong>{shownDuration(data.sessions.meanRecordedMs)}</strong></div><div><small>{$locale.t('ui.next.habits.sessions.longest')}</small><strong>{shownDuration(data.sessions.longestRecordedMs)}</strong></div></div>{/if}
 {#if data.rows?.length}<InsightPager {...sessionPage} pending={resource.pending} onPage={n=>offset=n}/><div class="table-scroll"><table><thead><tr>{#each data.columns??[] as col}<th>{col.label}</th>{/each}{#if onPeriod}<th>{$locale.t('ui.model.012')}</th>{/if}</tr></thead><tbody>{#each data.rows as row}<tr>{#each data.columns??[] as col}<td>{formatCell(row[col.key],col.format,col.key)}</td>{/each}{#if onPeriod}<td><button class="text-button" disabled={!dateOnly(row.firstAt)||!dateOnly(row.lastAt)} onclick={()=>showSession(row)}>{$locale.t('ui.next.common.history')}<Icon name="chevron" size={14}/></button></td>{/if}</tr>{/each}</tbody></table></div><InsightPager {...sessionPage} pending={resource.pending} onPage={n=>offset=n}/>{:else}<p class="subtle">{$locale.t('ui.next.common.empty')}</p>{/if}
 </section>
 {#if Object.keys(data.breakdown??{}).length}<details class="panel insight-panel"><summary><strong>{$locale.t('ui.next.habits.breakdown')}</strong></summary><p class="subtle">{$locale.t('ui.next.habits.breakdown.desc')}</p><div class="insight-grid two">{#each Object.entries(data.breakdown??{}) as [key,rows]}{#if rows.length}<article class="insight-subpanel"><h3>{$locale.t(groupLabels[key]??'ui.app.119')}</h3><div class="table-scroll"><table><thead><tr><th>{$locale.t('ui.app.119')}</th><th>{$locale.t('ui.detail-dialog.032')}</th><th>{$locale.t('ui.app.131')}</th><th>{$locale.t('ui.app.132')}</th></tr></thead><tbody>{#each rows as row}<tr><td>{String(row.label??row.key??'—')}</td><td>{shownCount(row.events)}</td><td>{shownCount(row.plays)}</td><td>{shownDuration(row.ms)}</td></tr>{/each}</tbody></table></div></article>{/if}{/each}</div></details>{/if}
 <InsightNote note={data.note??''}/>
{/if}
