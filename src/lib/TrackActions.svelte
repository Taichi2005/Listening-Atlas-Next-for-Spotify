<script lang="ts">
  import Icon from './Icon.svelte';
  import {openTrack} from './bridge';
  import {trackId,titleText,type Row} from './model';
  export let row:Row;
  export let onFind:((row:Row)=>void)|undefined=undefined;
  export let onError:(message:string)=>void=()=>{};
  $: id=trackId({uri:row.uri});
  async function open(){
    if(!id)return;
    try{await openTrack(id);}catch{onError('Spotifyのページを開けませんでした。');}
  }
</script>
<div class="track-actions">
  {#if id}
    <button class="text-button track-link" title="Spotifyの公式Webページを開く（再生は行いません）" aria-label={titleText(row)+' のSpotify Webページを開く'} onclick={open}><Icon name="spotify" size={16}/> Spotify <Icon name="external" size={12}/></button>
    {#if onFind}<button class="text-button" aria-label={titleText(row)+' の履歴で絞る'} title="曲ID完全一致で履歴を表示" onclick={()=>onFind?.(row)}><Icon name="search" size={13}/>履歴で絞る</button>{/if}
  {:else}
    <span class="muted-link">リンクなし</span>{#if onFind&&typeof row.title==='string'&&row.title.trim()}<button class="text-button" title="曲名でローカル検索。同名別曲も含む可能性があります" onclick={()=>onFind?.(row)}><Icon name="search" size={13}/>履歴で検索</button>{/if}
  {/if}
</div>

