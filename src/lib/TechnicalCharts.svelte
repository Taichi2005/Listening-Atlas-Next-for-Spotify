<script lang="ts">
  import TechnicalChart from './TechnicalChart.svelte';
  import type {TechnicalChartSpec} from './technical';
  export let charts:TechnicalChartSpec[]=[];
  export let dark=false;
</script>
{#if charts.length}
  <section class="technical-charts" aria-label="技術チャート">
    <div class="tech-heading"><span class="eyebrow">VISUAL ANALYSIS / 技術の可視化</span><h2>観測データの図表</h2><p class="subtle">技術期間に基づくグラフです。下の明細のページ切替では変わりません。</p></div>
    <div class="technical-chart-grid">{#each charts as spec (spec.id)}<TechnicalChart {spec} {dark}/>{/each}</div>
  </section>
{/if}

