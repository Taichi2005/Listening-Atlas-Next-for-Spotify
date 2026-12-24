<script lang="ts">
  import TechnicalChart from './TechnicalChart.svelte';
  import type {TechnicalChartSpec} from './technical';
  export let charts:TechnicalChartSpec[]=[];
  export let dark=false;
  let activeId='',secondId='',compare=false;
  $: if(!charts.some(c=>c.id===activeId))activeId=charts[0]?.id??'';
  $: active=charts.find(c=>c.id===activeId);
  $: if(charts.length<2)compare=false;
  $: if(!charts.some(c=>c.id===secondId&&c.id!==activeId))secondId=charts.find(c=>c.id!==activeId)?.id??'';
  $: second=charts.find(c=>c.id===secondId&&c.id!==activeId);
</script>
{#if charts.length}
  <section class="technical-charts" aria-label="技術チャート">
    <div class="tech-heading"><span class="eyebrow">VISUAL ANALYSIS / 技術の可視化</span><h2>観測データの図表</h2><p class="subtle">表示する図を選択し、グラフの棒・点から母数と根拠を確認できます。</p></div>
    {#if charts.length>1}<div class="tech-chart-picker" role="group" aria-label="表示するグラフ">{#each charts as item}<button class:chosen={item.id===activeId} aria-pressed={item.id===activeId} onclick={()=>activeId=item.id}>{item.title}</button>{/each}</div>{/if}
    {#if charts.length>1}<div class="tech-compare-options"><button class="outline-button compact" aria-pressed={compare} onclick={()=>compare=!compare}>{compare?'1図表示に戻す':'2図を比較'}</button>{#if compare}<label>比較する図<select aria-label="比較するグラフ" bind:value={secondId}>{#each charts.filter(c=>c.id!==activeId) as item}<option value={item.id}>{item.title}</option>{/each}</select></label>{/if}</div>{/if}
    <div class:tech-two-grid={compare&&Boolean(second)}>{#if active}{#key active.id}<TechnicalChart spec={active} {dark} compact={compare}/>{/key}{/if}{#if compare&&second}{#key second.id}<TechnicalChart spec={second} {dark} compact={true}/>{/key}{/if}</div>
  </section>
{/if}

