<script lang="ts">
  import { formatCell, type Column, type Row } from './model';
  import TrackActions from './TrackActions.svelte';
  import Icon from './Icon.svelte';
  import ArtworkThumb from './ArtworkThumb.svelte';
  import {targetFor,detailLabel,type DetailOpen} from './detail';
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
  export let onDetail:DetailOpen|undefined=undefined;
  export let onFind: ((row:Row)=>void) | undefined = undefined;
  export let selectList: ((id: number) => void) | undefined = undefined;
  $: compactTrack=tracks&&columns.some(c=>c.key==='title')&&columns.some(c=>c.key==='artist'||c.key==='album');
  $: display = columns.filter(c => !['markKey','marked','key','listId'].includes(c.key)&&!(compactTrack&&['artist','album'].includes(c.key)));
  $: numeric = new Set(display.filter(c=>c.format!=='boolean'&&rows.some(r=>typeof r[c.key]==='number')).map(c=>c.key));
  $: label = tracks ? '曲の操作' : '操作';
</script>
<!-- Keyboard access to the horizontally scrolling region is intentional. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div class="table-scroll" tabindex="0" role="region" aria-label="集計の詳細表（横スクロール可能）">
  <table>
    <thead><tr>{#if showArtwork}<th scope="col" class="art-cell">画像</th>{/if}{#each display as column}<th scope="col" class:num={numeric.has(column.key)}>{column.label}</th>{/each}{#if tracks || selectList || onDetail}<th scope="col">{label}</th>{/if}</tr></thead>
    <tbody>
      {#each rows as row}
        <tr>
          {#if showArtwork}<td class="art-cell"><ArtworkThumb {row} items={artworks} {onlineItems} {onlineEnabled} {onlineBusy} {onError} onEdit={onArtwork}/></td>{/if}
          {#each display as column}
            <td class:num={numeric.has(column.key)} title={column.format==='duration'&&typeof row[column.key]==='number'?String(row[column.key])+' ms':undefined} class:primary-cell={column === display[0]}>
              {#if column.key==='title'&&onDetail&&targetFor(row)}
                <button class="table-track-title" title="端末内の聴取詳細を開く" onclick={e=>onDetail?.(targetFor(row)!,row,e.currentTarget)}>{formatCell(row[column.key])}</button>
              {:else}{formatCell(row[column.key],['media','kind'].includes(column.key)?'media':column.format)}{/if}
              {#if compactTrack&&column.key==='title'}{#if row.artist}<div class="table-track-sub">{formatCell(row.artist)}</div>{/if}{#if row.album}<div class="table-track-sub">{formatCell(row.album)}</div>{/if}{/if}
            </td>
          {/each}
          {#if tracks || selectList || onDetail}
            <td class="action-cell">
              {#if selectList && typeof row.listId === 'number'}
                <button class="text-button" onclick={() => selectList?.(row.listId as number)}>明細 <Icon name="chevron" size={14}/></button>
              {:else}
                {#if onDetail&&targetFor(row)}<button class="detail-launch text-button" aria-label={String(row.title??row.artist??row.album??'記録')+' の聴取詳細を開く'} onclick={e=>onDetail?.(targetFor(row)!,row,e.currentTarget)}><Icon name="info" size={15}/>聴取詳細</button>{/if}
                {#if tracks}<TrackActions {row} {onError} {onFind}/>{/if}
              {/if}
            </td>
          {/if}
        </tr>
      {/each}
    </tbody>
  </table>
</div>
