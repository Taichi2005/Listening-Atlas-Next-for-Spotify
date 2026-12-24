<script lang="ts">
  import {locale,message as messageKey,setLanguage,languageOptions} from "./i18n";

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
  <section class="technical-charts" aria-label={$locale.t("ui.technical-charts.001")}>
    <div class="tech-heading"><span class="eyebrow">{$locale.t("ui.technical-charts.002")}</span><h2>{$locale.t("ui.technical-charts.003")}</h2><p class="subtle">{$locale.t("ui.technical-charts.004")}</p></div>
    {#if charts.length>1}<div class="tech-chart-picker" role="group" aria-label={$locale.t("ui.technical-charts.005")}>{#each charts as item}<button class:chosen={item.id===activeId} aria-pressed={item.id===activeId} onclick={()=>activeId=item.id}>{item.title}</button>{/each}</div>{/if}
    {#if charts.length>1}<div class="tech-compare-options"><button class="outline-button compact" aria-pressed={compare} onclick={()=>compare=!compare}>{compare?$locale.t("ui.technical-charts.006"):$locale.t("ui.technical-charts.007")}</button>{#if compare}<label>{$locale.t("ui.technical-charts.008")}<select aria-label={$locale.t("ui.technical-charts.009")} bind:value={secondId}>{#each charts.filter(c=>c.id!==activeId) as item}<option value={item.id}>{item.title}</option>{/each}</select></label>{/if}</div>{/if}
    <div class:tech-two-grid={compare&&Boolean(second)}>{#if active}{#key active.id}<TechnicalChart spec={active} {dark} compact={compare}/>{/key}{/if}{#if compare&&second}{#key second.id}<TechnicalChart spec={second} {dark} compact={true}/>{/key}{/if}</div>
  </section>
{/if}

