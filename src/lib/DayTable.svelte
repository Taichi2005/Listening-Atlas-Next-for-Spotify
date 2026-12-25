<script lang="ts">
 import {locale} from './i18n';
 import type {Row} from './model';
 import type {DetailOpen,DetailRange} from './detail';
 import {workTarget,recordTarget,countText,shownDuration} from './dayDetail';
 import Icon from './Icon.svelte';
 interface Props{rows:Row[];records?:boolean;scope:DetailRange;onDetail?:DetailOpen;pending?:boolean}
 let {rows,records=false,scope,onDetail,pending=false}:Props=$props();
 function name(row:Row){return typeof row.title==='string'&&row.title?row.title:$locale.t('ui.data-table.007');}
 function when(value:unknown){return typeof value==='string'&&value?$locale.date(value):'?';}
</script>
<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div class="table-scroll day-work-table" tabindex="0" role="region" aria-label={$locale.t(records?'ui.day.recordList':'ui.day.trackList')}>
 <table><thead><tr>
 {#if records}<th scope="col">{$locale.t('ui.day.recordTime')}</th>{/if}
 <th scope="col">{$locale.t('ui.day.track')}</th><th scope="col" class="num">{$locale.t('ui.day.duration')}</th>
 {#if !records}<th scope="col" class="num">{$locale.t('ui.day.positive')}</th><th scope="col" class="num">{$locale.t("ui.detail-dialog.025")}</th><th scope="col" class="num">{$locale.t('ui.day.records')}</th><th scope="col" class="num">{$locale.t('ui.day.zero')}</th><th scope="col" class="num">{$locale.t('ui.day.unknown')}</th><th scope="col">{$locale.t('ui.day.first')}</th><th scope="col">{$locale.t('ui.day.last')}</th>{/if}
 {#if onDetail}<th scope="col">{$locale.t('ui.day.work')}</th>{/if}
 </tr></thead><tbody>
 {#each rows as row}
  {@const work=workTarget(row)}{@const record=recordTarget(row)}
  <tr>
   {#if records}<td class="record-time">{when(row.at)}</td>{/if}
   <td class="primary-cell day-work-name">
    {#if work&&onDetail}<button class="table-track-title" disabled={pending} onclick={e=>onDetail?.(work,row,e.currentTarget,scope)}>{name(row)}</button>
    {:else}{name(row)}{/if}
    {#if row.artist}<div class="table-track-sub">{String(row.artist)}</div>{/if}
    {#if row.album}<div class="table-track-sub">{String(row.album)}</div>{/if}
    {#if !work}<div class="table-track-sub">{$locale.t('ui.day.unidentified')}</div>{/if}
   </td>
   <td class="num">{shownDuration(row.ms)}{#if typeof row.ms==='number'&&row.ms>=0}<small class="exact-ms">{$locale.number(row.ms)} ms</small>{/if}</td>
   {#if !records}<td class="num">{countText($locale,row.plays)}</td><td class="num">{countText($locale,row.plays30)}</td><td class="num">{countText($locale,row.events)}</td><td class="num">{countText($locale,row.zero)}</td><td class="num">{countText($locale,row.missing)}</td><td>{when(row.firstAt)}</td><td>{when(row.lastAt)}</td>{/if}
   {#if onDetail}<td class="action-cell day-detail-actions">
    {#if record&&(!work||records)}<button class="text-button day-record-launch" disabled={pending} data-record-id={String(record.opts.id)} aria-label={name(row)+' · '+$locale.t('ui.day.record')+(records?' · '+when(row.at):'')} onclick={e=>onDetail?.(record,row,e.currentTarget,scope)}><Icon name="history" size={15}/>{$locale.t('ui.day.record')}</button>{/if}
    {#if work}<button class="text-button day-work-launch" disabled={pending} aria-label={name(row)+' · '+$locale.t('ui.day.work')} onclick={e=>onDetail?.(work,row,e.currentTarget,scope)}><Icon name="info" size={15}/>{$locale.t('ui.day.work')}</button>{/if}
   </td>{/if}
  </tr>
 {/each}
 </tbody></table>
</div>
