<script lang="ts">
  import {locale,message as messageKey,setLanguage,languageOptions} from "./i18n";

  import Icon from './Icon.svelte';
  import {openArtworkSource} from './bridge';
  import {validMbid} from './artwork';
  export let mbid:string|null|undefined;
  export let title='';
  export let onError:(message:string)=>void=()=>{};
  async function open(){if(!validMbid(mbid))return;try{await openArtworkSource(mbid);}catch{onError(messageKey("ui.artwork-source.001"));}}
</script>
{#if validMbid(mbid)}
  <button class="art-source-link" aria-label={title+$locale.t("ui.artwork-source.002")} title={$locale.t("ui.artwork-source.003")} onclick={open}>{$locale.t("ui.artwork-source.004")} <Icon name="external" size={10}/></button>
{/if}

