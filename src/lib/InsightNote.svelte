<script lang="ts">
 import {locale} from './i18n';
 export let note='';
</script>
{#if note}<details class="panel insight-note"><summary>{$locale.t('ui.next.common.evidence')}</summary><p class="subtle">{note}</p></details>{/if}
