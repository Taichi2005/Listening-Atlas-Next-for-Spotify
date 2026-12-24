<script lang="ts">
  import {openEntity} from './bridge';
  import {entityUri} from './detail';
  import Icon from './Icon.svelte';
  export let uri:unknown;
  export let label='Spotifyで開く';
  export let title='';
  export let onError:(message:string)=>void=()=>{};
  async function open(){if(!entityUri(uri))return;try{await openEntity(uri);}catch{onError('Spotifyの公式Webページを開けませんでした。');}}
</script>
{#if entityUri(uri)}
<button class="text-button entity-link" aria-label={(title?title+' の':'')+label} title="Spotify公式Webページを開く（再生しません）" onclick={open}><Icon name="spotify" size={16}/>{label}<Icon name="external" size={12}/></button>
{/if}
