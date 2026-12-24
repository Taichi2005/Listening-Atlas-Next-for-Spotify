<script lang="ts">
  import Icon from './Icon.svelte';
  import ArtworkThumb from './ArtworkThumb.svelte';
  import type {ArtworkMap,OnlineArtworkMap} from './artwork';
  import TrackActions from './TrackActions.svelte';
  import {titleText, artistText, trackId, formatCell, type Row} from './model';
  export let rows: Row[];
  export let artworks:ArtworkMap={};
  export let onlineItems:OnlineArtworkMap={};
  export let onlineEnabled=false;
  export let onlineBusy=false;
  export let onArtwork:((row:Row,trigger:HTMLElement)=>void)|undefined=undefined;
  export let pending: string[] = [];
  export let onMark: (key: string, value: boolean) => void;
  export let onFind: ((title:string)=>void) | undefined = undefined;
  export let onError: (message: string) => void;
</script>
<div class="candidate-grid">
  {#each rows as row}
    <article class="candidate">
      <div class="candidate-top">
        <ArtworkThumb {row} items={artworks} {onlineItems} {onlineEnabled} {onlineBusy} {onError} large={true} onEdit={onArtwork}/>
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



