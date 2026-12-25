<script lang="ts">
 import {tick} from 'svelte';
 import {locale} from './i18n';
 import {shownDuration,countText,slotLabel,slotStatus,slotText,type DaySlot} from './dayDetail';
 import Icon from './Icon.svelte';
 interface Props{slots:DaySlot[];minuteMode?:boolean;selected:number|null;pending?:boolean;onSelect:(index:number,trigger:HTMLElement)=>void;}
 let {slots,minuteMode=false,selected,pending=false,onSelect}:Props=$props();
 let chart=$state<HTMLDivElement>();
 let focusIndex=$state(0);
 let max=$derived(Math.max(0,...slots.map(s=>typeof s.ms==='number'&&s.ms>=0?s.ms:0)));
 let hasMeasured=$derived(slots.some(s=>typeof s.ms==='number'&&s.ms>=0)); let title=$derived(minuteMode?'ui.day.minuteChart':'ui.day.hourly');
 function height(s:DaySlot){return typeof s.ms==='number'&&s.ms>0&&max>0?Math.max(2,100*s.ms/max):0;}
 function choose(i:number,trigger:HTMLElement){focusIndex=i;onSelect(i,trigger);}
 async function move(e:KeyboardEvent,i:number){
  let next=i;
  if(e.key==='ArrowRight'||e.key==='ArrowDown')next=i+1;else if(e.key==='ArrowLeft'||e.key==='ArrowUp')next=i-1;else if(e.key==='Home')next=0;else if(e.key==='End')next=slots.length-1;else return;
  e.preventDefault();focusIndex=Math.max(0,Math.min(slots.length-1,next));await tick();chart?.querySelector<HTMLButtonElement>('[data-slot="'+focusIndex+'"]')?.focus();
 }
</script>
<div class="day-slot-card" class:minute={minuteMode}>
 <div class="day-slot-head"><div><h3>{$locale.t(title)}</h3><p class="subtle">{$locale.t('ui.day.slotHint')}</p></div><div class="day-scale-label"><span>{$locale.t('ui.day.duration')}</span><strong>{hasMeasured?$locale.number(max)+" ms":$locale.t("ui.day.unknown")}</strong></div></div>
 <!-- The horizontal region intentionally supports keyboard scrolling. -->
 <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
 <div class="day-plot-scroll" role="region" aria-label={$locale.t(title)} tabindex="0">
  <div class="day-plot-shell">
   <div class="day-y-axis" aria-hidden="true">{#each [1,0.75,0.5,0.25,0] as f}<span>{hasMeasured?shownDuration(Math.round(max*f)):"—"}</span>{/each}</div>
   <div class="day-slot-plot" bind:this={chart} style:grid-template-columns={'repeat('+slots.length+',minmax('+(minuteMode?'25':'29')+'px,1fr))'}>
    {#each slots as slot,i}
     <button type="button" data-slot={i} data-status={slot.status} class="day-slot" class:chosen={selected===i} aria-pressed={selected===i} aria-label={slotText($locale,slot,minuteMode)} title={slotText($locale,slot,minuteMode)} tabindex={focusIndex===i?0:-1} onkeydown={e=>move(e,i)} onclick={e=>choose(i,e.currentTarget)}>
      <span class="day-slot-track"><i style:height={height(slot)+'%'}></i>{#if slot.ms===0&&slot.events>0}<b class="day-zero-marker"></b>{/if}</span><span class="day-slot-x">{slotLabel(slot,minuteMode)}</span>
     </button>
    {/each}
   </div>
  </div>
 </div>
 <p class="subtle day-scroll-hint">{$locale.t("ui.day.scrollHint")}</p><div class="heat-legend day-slot-legend">{#each [['known','ui.day.known'],['partial','ui.day.partial'],['unknown','ui.day.unknown'],['empty','ui.day.empty'],['outside','ui.day.outside'],['zero','ui.day.zero']] as pair}<span><i class="day-key" data-status={pair[0]}></i>{$locale.t(pair[1])}</span>{/each}</div>
 <details class="tech-values day-slot-values"><summary>{$locale.t('ui.day.allSlots')}</summary>
  <div class="table-scroll"><table><thead><tr><th scope="col">{$locale.t(minuteMode?'ui.day.minuteLabel':'ui.day.hourLabel')}</th><th scope="col">{$locale.t('ui.day.duration')}</th><th scope="col">{$locale.t('ui.day.positive')}</th><th scope="col">{$locale.t('ui.day.records')}</th><th scope="col">{$locale.t('ui.day.zero')}</th><th scope="col">{$locale.t('ui.day.unknown')}</th><th scope="col">{$locale.t('ui.day.status')}</th><th scope="col">{$locale.t('ui.day.scope')}</th></tr></thead>
  <tbody>{#each slots as slot,i}<tr class:selected-slot-row={selected===i}><td>{slotLabel(slot,minuteMode)}</td><td>{shownDuration(slot.ms)}{#if slot.ms!==null}<small class="exact-ms">{$locale.number(slot.ms)} ms</small>{/if}</td><td>{countText($locale,slot.plays)}</td><td>{countText($locale,slot.events)}</td><td>{countText($locale,slot.zero)}</td><td>{countText($locale,slot.missing)}</td><td>{slotStatus($locale,slot)}</td><td><button class="text-button" data-slot-table={i} aria-pressed={selected===i} onclick={e=>choose(i,e.currentTarget)}>{slotLabel(slot,minuteMode)} <Icon name="chevron" size={14}/></button></td></tr>{/each}</tbody>
  </table></div>
 </details>
</div>
