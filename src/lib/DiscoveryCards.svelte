<script lang="ts">
  import Icon from './Icon.svelte';
  import TrackActions from './TrackActions.svelte';
  import {titleText, artistText, trackId, formatCell, type Row} from './model';
  export let rows: Row[];
  export let pending: string[] = [];
  export let onMark: (key: string, value: boolean) => void;
  export let onFind: ((title:string)=>void) | undefined = undefined;
  export let onError: (message: string) => void;
</script>
<div class="candidate-grid">
  {#each rows as row}
    <article class="candidate">
      <div class="candidate-top">
        <span class="mini-cover"><Icon name="music" size={25}/></span>
        <div class="candidate-title"><h3>{titleText(row)}</h3><p>{artistText(row) || 'アーティスト名なし'}</p></div>
      </div>
      <div class="candidate-meta"><span class="chip">{formatCell(row.source)}</span>{#if typeof row.score === 'number'}<span class="chip">ルール点 {formatCell(row.score)}</span>{/if}</div>
      {#if row.album}<p class="subtle">{formatCell(row.album)}</p>{/if}
      <div class="candidate-reason"><span class="eyebrow">根拠</span><p>{formatCell(row.reason)}</p></div>
      <div class="candidate-actions">
        <TrackActions {row} {onError} {onFind}/>
        {#if typeof row.uri === 'string' && trackId({uri:row.uri})}
          <button class="outline-button compact" aria-pressed={Boolean(row.marked)} disabled={pending.includes(row.uri)} onclick={()=>onMark(String(row.uri),!row.marked)}>
            <Icon name={row.marked?'check':'star'} size={16}/>{row.marked?'印あり':'印を付ける'}
          </button>
        {/if}
      </div>
    </article>
  {/each}
</div>

