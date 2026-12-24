<script lang="ts">
  import Icon from './Icon.svelte';
  import {openArtworkSource} from './bridge';
  import {validMbid} from './artwork';
  export let mbid:string|null|undefined;
  export let title='';
  export let onError:(message:string)=>void=()=>{};
  async function open(){if(!validMbid(mbid))return;try{await openArtworkSource(mbid);}catch{onError('出典ページを開けませんでした。');}}
</script>
{#if validMbid(mbid)}
  <button class="art-source-link" aria-label={title+' の MusicBrainz / Cover Art Archive 出典を開く'} title="MusicBrainz / Cover Art Archive の代表ジャケット・出典（外部ページ）" onclick={open}>出典 <Icon name="external" size={10}/></button>
{/if}

