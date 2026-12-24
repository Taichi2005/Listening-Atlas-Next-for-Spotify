<script lang="ts">
  import Icon from './Icon.svelte';
  import {openTrack} from './bridge';
  import {trackId, titleText, type Row} from './model';
  export let row: Row;
  export let onFind: ((title:string)=>void) | undefined = undefined;
  export let onError: (message: string) => void = () => {};
  $: id = trackId({uri:row.uri});
  async function open() {
    if (!id) return;
    try { await openTrack(id); }
    catch { onError('Spotifyのページを開けませんでした。'); }
  }
</script>
{#if id}
  <button class="text-button track-link" title="Spotifyの公式Webページを開く（再生は行いません）" aria-label={titleText(row)+' のSpotify Webページを開く'} onclick={open}><Icon name="spotify" size={16}/> Spotify <Icon name="external" size={12}/></button>
{:else}
  <span class="muted-link">リンクなし</span>{#if onFind && typeof row.title==='string' && row.title.trim()} <button class="text-button" onclick={()=>onFind?.(String(row.title))}><Icon name="search" size={13}/>履歴で検索</button>{/if}
{/if}

