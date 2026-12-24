<script lang="ts">
  import {locale,message as messageKey,setLanguage,languageOptions} from "./i18n";

  import {formatCell,type Column,type Row} from './model';
  export let row:Row;
  export let columns:Column[]=[];
  const allowed=new Set(['at','ts','title','artist','album','media','ms','skipped','shuffle','offline','platform','reason_start','reason_end','source']);
  let preferred:Column[];
  $: preferred=[{key:'at',label:$locale.t("ui.detail-dialog.059")},{key:'title',label:$locale.t("ui.event-facts.001")},{key:'artist',label:$locale.t("ui.event-facts.002")},{key:'album',label:$locale.t("ui.app.129")},{key:'media',label:$locale.t("ui.app.119"),format:'media'},{key:'ms',label:$locale.t("ui.app.132"),format:'duration'},{key:'platform',label:$locale.t("ui.detail-dialog.006")},{key:'skipped',label:$locale.t("ui.detail-dialog.009"),format:'boolean'},{key:'shuffle',label:$locale.t("ui.detail-dialog.010"),format:'boolean'},{key:'offline',label:$locale.t("ui.detail-dialog.011"),format:'boolean'},{key:'reason_start',label:$locale.t("ui.detail-dialog.007")},{key:'reason_end',label:$locale.t("ui.detail-dialog.008")},{key:'source',label:$locale.t("ui.event-facts.003")}];
  $: facts=[...preferred,...columns.filter(c=>allowed.has(c.key)&&!preferred.some(x=>x.key===c.key))].filter(c=>row[c.key]!==undefined&&row[c.key]!==null&&row[c.key]!=='');
</script>
{#if facts.length}<dl class="detail-facts">{#each facts as c}<div><dt>{c.label}</dt><dd>{$locale.read((formatCell(row[c.key],c.format,c.key)))}{#if c.format==='duration'&&typeof row[c.key]==='number'}<small>{row[c.key]} ms</small>{/if}</dd></div>{/each}</dl>{:else}<p class="subtle">{$locale.t("ui.event-facts.004")}</p>{/if}
