<script lang="ts">
  import {locale,message as messageKey,setLanguage,languageOptions} from "./i18n";

  import {number} from './model';
  export let result:Record<string,unknown>;
  let fields:[string,string][];
  $: fields=[
    ['historyRows',$locale.t("ui.import-result-summary.001")],['technicalObservations',$locale.t("ui.import-result-summary.002")],['savedItems',$locale.t("ui.import-result-summary.003")],['playlistItems',$locale.t("ui.import-result-summary.004")],
    ['wrappedRows',$locale.t("ui.import-result-summary.005")],['recommendationSlots',$locale.t("ui.import-result-summary.006")]
  ];
  let names:Record<string,string>;
  $: names={account:$locale.t("ui.import-result-summary.007"),extended:$locale.t("ui.import-result-summary.008"),technical:$locale.t("ui.import-result-summary.009")};
  $: sources=Array.isArray(result.sources)?result.sources.filter(x=>typeof x==='string').map(x=>names[x]??$locale.t("ui.import-result-summary.010")):[];
  $: counts=fields.filter(([key])=>typeof result[key]==='number'&&Number.isFinite(result[key])&&Number(result[key])>=0);
</script>
{#if counts.length||sources.length}
<div class="import-summary">
  <strong>{$locale.t("ui.import-result-summary.011")}</strong>
  {#if sources.length}<p class="subtle">{$locale.t("ui.import-result-summary.012")}{sources.join($locale.t("ui.import-result-summary.013"))}</p>{/if}
  {#if typeof result.primarySource==='string'}<p class="subtle">{$locale.t("ui.import-result-summary.014")}{names[result.primarySource]??$locale.t("ui.import-result-summary.010")}</p>{/if}
  <div class="import-counts">{#each counts as [key,label]}<span class="chip">{label} <b>{$locale.read((number(Number(result[key]))))}</b> {$locale.t("ui.app.169")}</span>{/each}</div>
  <p class="subtle">{$locale.t("ui.import-result-summary.015")}</p>
</div>{/if}


