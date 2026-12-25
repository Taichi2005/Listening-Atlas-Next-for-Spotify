<script lang="ts">
 import {locale} from './i18n';
 import Empty from './Empty.svelte';
 import Icon from './Icon.svelte';
 import {periodText,type PageResult} from './advanced';
 export let data:PageResult|null;
 export let pending=false;
 export let error='';
 export let retry:()=>void;
</script>
{#if pending&&!data}<div class="panel loading-panel" role="status"><span class="spinner"></span>{$locale.t('ui.next.common.loading')}</div>
{:else if error&&!data}<div class="panel"><Empty icon="info" title={$locale.t('ui.app.157')} text={$locale.text(error)}><button class="outline-button" onclick={retry}>{$locale.t('ui.app.016')}</button></Empty></div>
{:else if data}
 {#if pending}<div class="timeline-loading" role="status"><span class="spinner"></span>{$locale.t('ui.next.common.updating')}</div>{/if}
 {#if error}<div class="notice" role="alert"><Icon name="info" size={16}/><span>{$locale.text(error)}</span><button class="outline-button compact" onclick={retry}>{$locale.t('ui.app.016')}</button></div>{/if}
 {#if data.coverage}<div class="insight-coverage"><Icon name="shield" size={16}/><strong>{$locale.t('ui.next.common.coverage')}</strong><span>{periodText($locale,data.coverage)}</span></div>{/if}
 {/if}
