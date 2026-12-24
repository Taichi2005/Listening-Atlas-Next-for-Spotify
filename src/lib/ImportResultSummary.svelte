<script lang="ts">
  import {number} from './model';
  export let result:Record<string,unknown>;
  const fields:[string,string][]=[
    ['historyRows','履歴'],['technicalObservations','技術観測行'],['savedItems','保存項目'],['playlistItems','プレイリスト項目'],
    ['wrappedRows','年次サマリー行'],['recommendationSlots','推薦掲載枠']
  ];
  const names:Record<string,string>={account:'通常履歴・アカウント',extended:'拡張履歴',technical:'技術データ'};
  $: sources=Array.isArray(result.sources)?result.sources.filter(x=>typeof x==='string').map(x=>names[x]??'その他'):[];
  $: counts=fields.filter(([key])=>typeof result[key]==='number'&&Number.isFinite(result[key])&&Number(result[key])>=0);
</script>
{#if counts.length||sources.length}
<div class="import-summary">
  <strong>取り込み後のデータ（プロファイル全体）</strong>
  {#if sources.length}<p class="subtle">取込済みの種類：{sources.join('・')}</p>{/if}
  {#if typeof result.primarySource==='string'}<p class="subtle">主履歴：{names[result.primarySource]??'その他'}</p>{/if}
  <div class="import-counts">{#each counts as [key,label]}<span class="chip">{label} <b>{number(Number(result[key]))}</b> 件</span>{/each}</div>
  <p class="subtle">今回の追加件数ではなく、取り込み後に保存されている全件数です。</p>
</div>{/if}


