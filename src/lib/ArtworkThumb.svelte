<script lang="ts">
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
  $: title=titleText(row);
  $: shortStatus=!onlineAlbumKey(key)?'対象外':automatic?.status==='ambiguous'?'照合保留':automatic?.status==='missing'?'未発見':automatic?.status==='error'?'取得失敗':automatic?.status==='disabled'?'停止':automatic?.status==='deferred'?'未照会':onlineBusy?'照合中':'未取得';
  $: description=localData?sourceLabel(item?.source):autoData?'オンライン代表ジャケット':statusLabel(automatic,Boolean(onlineAlbumKey(key)),onlineEnabled,onlineBusy);
</script>
<div class="art-thumb-wrap" class:online={onlineEnabled}>
{#if key && onEdit}
  <button class="art-thumb" class:large class:has-art={Boolean(data)} title={description+' · 画像の詳細'} aria-label={title+' の画像の詳細（'+description+'）'} onclick={e=>onEdit?.(row,e.currentTarget)}>
    {#if data}<img src={data} alt={title+' の'+description}/>{:else}<Icon name="music" size={large?23:17}/>{/if}
    <span class="art-edit" aria-hidden="true">···</span>
  </button>
  {#if !localData&&autoData}<ArtworkSource mbid={automatic?.mbid} {title} {onError}/>
  {:else if onlineEnabled&&!localData}<span class="art-state" title={description} aria-label={description}>{shortStatus}</span>{/if}
{:else}
  <span class="art-thumb art-unavailable" class:large title="曲・アルバムの識別情報が不足しているため画像を照合できません" role="img" aria-label="画像なし（識別情報不足のため設定できません）"><Icon name="music" size={large?23:17}/></span>
  {#if onlineEnabled}<span class="art-state" title="識別情報なし">対象外</span>{/if}
{/if}
</div>


