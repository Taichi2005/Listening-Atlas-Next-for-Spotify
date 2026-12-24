<script lang="ts">
  import { formatCell, type Column, type Row } from './model';
  import TrackActions from './TrackActions.svelte';
  import Icon from './Icon.svelte';
  import ArtworkThumb from './ArtworkThumb.svelte';
  import type {ArtworkMap,OnlineArtworkMap} from './artwork';
  export let columns: Column[];
  export let rows: Row[];
  export let tracks = false;
  export let showArtwork=false;
  export let artworks:ArtworkMap={};
  export let onlineItems:OnlineArtworkMap={};
  export let onlineEnabled=false;
  export let onlineBusy=false;
  export let onArtwork:((row:Row,trigger:HTMLElement)=>void)|undefined=undefined;
  export let onError: (message: string) => void = () => {};
  export let onFind: ((title:string)=>void) | undefined = undefined;
  export let selectList: ((id: number) => void) | undefined = undefined;
  $: display = columns.filter(c => !['markKey','marked','key','listId'].includes(c.key));
  $: numeric = new Set(display.filter(c=>c.format!=='boolean'&&rows.some(r=>typeof r[c.key]==='number')).map(c=>c.key));
  $: label = tracks ? '曲の操作' : '操作';
</script>
<!-- Keyboard access to the horizontally scrolling region is intentional. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div class="table-scroll" tabindex="0" role="region" aria-label="集計の詳細表（横スクロール可能）">
  <table>
    <thead><tr>{#if showArtwork}<th scope="col" class="art-cell">画像</th>{/if}{#each display as column}<th scope="col" class:num={numeric.has(column.key)}>{column.label}</th>{/each}{#if tracks || selectList}<th scope="col">{label}</th>{/if}</tr></thead>
    <tbody>
      {#each rows as row}
        <tr>
          {#if showArtwork}<td class="art-cell"><ArtworkThumb {row} items={artworks} {onlineItems} {onlineEnabled} {onlineBusy} {onError} onEdit={onArtwork}/></td>{/if}
          {#each display as column}
            <td class:num={numeric.has(column.key)} title={column.format==='duration'&&typeof row[column.key]==='number'?String(row[column.key])+' ms':undefined} class:primary-cell={column === display[0]}>
              {formatCell(row[column.key],['media','kind'].includes(column.key)?'media':column.format)}
            </td>
          {/each}
          {#if tracks || selectList}
            <td class="action-cell">
              {#if selectList && typeof row.listId === 'number'}
                <button class="text-button" onclick={() => selectList?.(row.listId as number)}>明細 <Icon name="chevron" size={14}/></button>
              {:else if tracks}
                <TrackActions {row} {onError} {onFind}/>
              {/if}
            </td>
          {/if}
        </tr>
      {/each}
    </tbody>
  </table>
</div>



