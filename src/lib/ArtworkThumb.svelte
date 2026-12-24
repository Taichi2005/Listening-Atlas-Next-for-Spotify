<script lang="ts">
  import {locale,message as messageKey,setLanguage,languageOptions} from "./i18n";

  import Icon from './Icon.svelte';
  import ArtworkSource from './ArtworkSource.svelte';
  import type { Row } from './model';
  import {titleText} from './model';
  import {rowArtworkKey,rowArtwork,artworkData,sourceLabel,onlineAlbumKey,onlineItemFor,onlineImage,statusLabel,type ArtworkMap,type OnlineArtworkMap} from './artwork';
  export let row:Row;
  export let items:ArtworkMap={};
  export let onlineItems:OnlineArtworkMap={};
  export let onlineEnabled=false;
  export let onlineBusy=false;
  export let large=false;
  export let onEdit: ((row:Row,trigger:HTMLElement)=>void)|undefined=undefined;
  export let onError:(message:string)=>void=()=>{};
  $: key=rowArtworkKey(row);
  $: item=rowArtwork(row,items);
  $: automatic=onlineEnabled?onlineItemFor(key,onlineItems):undefined;
  $: localData=artworkData(item?.data);
  $: autoData=onlineImage(automatic);
  $: data=localData||autoData;
  $: title=$locale.read(titleText(row));
  $: shortStatus=!onlineAlbumKey(key)?$locale.t("ui.artwork-thumb.001"):automatic?.status==='ambiguous'?$locale.t("ui.app.032"):automatic?.status==='missing'?$locale.t("ui.artwork-network-settings.019"):automatic?.status==='error'?$locale.t("ui.artwork.013"):automatic?.status==='disabled'?$locale.t("ui.artwork-thumb.002"):automatic?.status==='deferred'?$locale.t("ui.artwork-network-settings.021"):onlineBusy?$locale.t("ui.artwork-network-settings.014"):$locale.t("ui.artwork-thumb.003");
  $: description=localData?sourceLabel(item?.source):autoData?$locale.t("ui.artwork-thumb.004"):statusLabel(automatic,Boolean(onlineAlbumKey(key)),onlineEnabled,onlineBusy);
</script>
<div class="art-thumb-wrap" class:online={onlineEnabled}>
{#if key && onEdit}
  <button class="art-thumb" class:large class:has-art={Boolean(data)} title={description+$locale.t("ui.artwork-thumb.005")} aria-label={title+$locale.t("ui.artwork-thumb.006")+description+'）'} onclick={e=>onEdit?.(row,e.currentTarget)}>
    {#if data}<img src={data} alt={title+$locale.t("ui.artwork-dialog.010")+description}/>{:else}<Icon name="music" size={large?23:17}/>{/if}
    <span class="art-edit" aria-hidden="true">···</span>
  </button>
  {#if !localData&&autoData}<ArtworkSource mbid={automatic?.mbid} {title} {onError}/>
  {:else if onlineEnabled&&!localData}<span class="art-state" title={description} aria-label={description}>{shortStatus}</span>{/if}
{:else}
  <span class="art-thumb art-unavailable" class:large title={$locale.t("ui.artwork-thumb.007")} role="img" aria-label={$locale.t("ui.artwork-thumb.008")}><Icon name="music" size={large?23:17}/></span>
  {#if onlineEnabled}<span class="art-state" title={$locale.t("ui.artwork-thumb.009")}>{$locale.t("ui.artwork-thumb.001")}</span>{/if}
{/if}
</div>


