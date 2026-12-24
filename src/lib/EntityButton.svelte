<script lang="ts">
  import {locale,message as messageKey,setLanguage,languageOptions} from "./i18n";

  import {openEntity} from './bridge';
  import {entityUri} from './detail';
  import Icon from './Icon.svelte';
  export let uri:unknown;
  export let label="ui.entity-button.001";
  export let title='';
  export let onError:(message:string)=>void=()=>{};
  async function open(){if(!entityUri(uri))return;try{await openEntity(uri);}catch{onError(messageKey("ui.entity-button.002"));}}
</script>
{#if entityUri(uri)}
<button class="text-button entity-link" aria-label={(title?title+$locale.t("ui.artwork-dialog.010"):'')+$locale.text(label)} title={$locale.t("ui.entity-button.003")} onclick={open}><Icon name="spotify" size={16}/>{$locale.text(label)}<Icon name="external" size={12}/></button>
{/if}
