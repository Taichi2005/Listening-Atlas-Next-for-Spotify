<script lang="ts">
  import type { Summary } from './model';
  import {summaryText} from './model';
  import Icon from './Icon.svelte';
  export let items: Summary[] = [];
</script>
{#snippet tile(item:Summary,i:number)}
  <div class="stat">
    <div class="stat-mark" class:featured={i===0}><span></span> {String(i+1).padStart(2,'0')}</div>
    <div class="stat-label">{item.label}</div>
    <div class="stat-value" title={item.unit==='ms'&&typeof item.value==='number'?item.value.toLocaleString('ja-JP')+' ms':undefined}>{summaryText(item)}</div>
  </div>
{/snippet}
{#if items.length}
  <div class="stats-grid" aria-label="集計サマリー">
    {#each items.slice(0,3) as item,i}{@render tile(item,i)}{/each}
  </div>
  {#if items.length>3}
    <details class="extra-stats">
      <summary><span class="eyebrow">集計の詳細</span><span>{items.length-3} 項目</span><Icon name="down" size={16}/></summary>
      <div class="stats-grid" aria-label="追加の集計サマリー">
        {#each items.slice(3) as item,i}{@render tile(item,i+3)}{/each}
      </div>
    </details>
  {/if}
{/if}

