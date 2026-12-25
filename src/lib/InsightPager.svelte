<script lang="ts">
 import {locale} from './i18n';
 import Icon from './Icon.svelte';
 export let offset=0;
 export let total=0;
 export let limit=40;
 export let pending=false;
 export let onPage:(offset:number)=>void;
</script>
{#if total>0}<div class="pagination" aria-label={$locale.t('ui.app.176')}><span>{$locale.number(offset+1)}–{$locale.number(Math.min(total,offset+limit))} / {$locale.number(total)} {$locale.t('ui.app.169')}</span><div><button class="outline-button compact" disabled={pending||offset<=0} onclick={()=>onPage(Math.max(0,offset-limit))}><Icon name="left" size={16}/>{$locale.t('ui.app.172')}</button><button class="outline-button compact" disabled={pending||offset+limit>=total} onclick={()=>onPage(offset+limit)}>{$locale.t('ui.app.174')}<Icon name="chevron" size={16}/></button></div></div>{/if}
