<script lang="ts">
  import {locale,message as messageKey,setLanguage,languageOptions} from "./i18n";

  import Icon from './Icon.svelte';
  import {openTrack} from './bridge';
  import {trackId,titleText,type Row} from './model';
  export let row:Row;
  export let onFind:((row:Row)=>void)|undefined=undefined;
  export let onError:(message:string)=>void=()=>{};
  $: id=trackId({uri:row.uri});
  async function open(){
    if(!id)return;
    try{await openTrack(id);}catch{onError(messageKey("ui.track-actions.001"));}
  }
</script>
<div class="track-actions">
  {#if id}
    <button class="text-button track-link" title={$locale.t("ui.track-actions.002")} aria-label={$locale.read((titleText(row)+$locale.t("ui.track-actions.003")))} onclick={open}><Icon name="spotify" size={16}/> Spotify <Icon name="external" size={12}/></button>
    {#if onFind}<button class="text-button" aria-label={$locale.read((titleText(row)+$locale.t("ui.track-actions.004")))} title={$locale.t("ui.track-actions.005")} onclick={()=>onFind?.(row)}><Icon name="search" size={13}/>{$locale.t("ui.track-actions.006")}</button>{/if}
  {:else}
    <span class="muted-link">{$locale.t("ui.track-actions.007")}</span>{#if onFind&&typeof row.title==='string'&&row.title.trim()}<button class="text-button" title={$locale.t("ui.track-actions.008")} onclick={()=>onFind?.(row)}><Icon name="search" size={13}/>{$locale.t("ui.track-actions.009")}</button>{/if}
  {/if}
</div>

