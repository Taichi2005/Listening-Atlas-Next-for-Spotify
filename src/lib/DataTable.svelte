<script lang="ts">
  import {locale,message as messageKey,setLanguage,languageOptions} from "./i18n";

  import { formatCell, type Column, type Row } from './model';
  import TrackActions from './TrackActions.svelte';
  import Icon from './Icon.svelte';
  import ArtworkThumb from './ArtworkThumb.svelte';
  import {targetFor,detailLabel,type DetailOpen} from './detail'; import {playlistName,playlistStatus} from './playlist';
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
  export let selectList: ((id:number,row?:Row,trigger?:HTMLElement)=>void) | undefined = undefined;
  $: compactTrack=tracks&&columns.some(c=>c.key==='title')&&columns.some(c=>c.key==='artist'||c.key==='album');
  $: display = columns.filter(c => !['markKey','marked','key','listId'].includes(c.key)&&!(compactTrack&&['artist','album'].includes(c.key)));
  $: numeric = new Set(display.filter(c=>c.format!=='boolean'&&rows.some(r=>typeof r[c.key]==='number')).map(c=>c.key));
  $: label = tracks ? $locale.t("ui.data-table.001") : $locale.t("ui.data-table.002");
</script>
<!-- Keyboard access to the horizontally scrolling region is intentional. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div class="table-scroll" class:playlist-table={Boolean(selectList)} tabindex="0" role="region" aria-label={$locale.t("ui.data-table.003")}>
  <table>
    <thead><tr>{#if showArtwork}<th scope="col" class="art-cell">{$locale.t("ui.data-table.004")}</th>{/if}{#each display as column}<th scope="col" class:num={numeric.has(column.key)}>{column.label}</th>{/each}{#if tracks || selectList || onDetail}<th scope="col">{label}</th>{/if}</tr></thead>
    <tbody>
      {#each rows as row}
        <tr>
          {#if showArtwork}<td class="art-cell"><ArtworkThumb {row} items={artworks} {onlineItems} {onlineEnabled} {onlineBusy} {onError} onEdit={onArtwork}/></td>{/if}
          {#each display as column}
            <td class:num={numeric.has(column.key)} title={column.format==='duration'&&typeof row[column.key]==='number'?String(row[column.key])+' ms':undefined} class:primary-cell={column === display[0]}>
                            {#if selectList&&column.key==='title'&&typeof row.listId==='number'}
                <button class="playlist-name-button table-track-title" data-playlist-id={row.listId} aria-describedby={"playlist-meta-"+row.listId} onclick={e=>selectList?.(row.listId as number,row,e.currentTarget)}>{playlistName(row,row.listId,$locale)}</button>
                <div class="table-track-sub playlist-subtitle" id={"playlist-meta-"+row.listId}>{$locale.t('ui.playlist.localId',{id:row.listId})}{#if playlistStatus(row,$locale)} · {playlistStatus(row,$locale)}{/if}</div>
              {:else if column.key==='title'&&onDetail&&targetFor(row)}
                <button class="table-track-title" title={$locale.t("ui.data-table.005")} onclick={e=>onDetail?.(targetFor(row)!,row,e.currentTarget)}>{$locale.read((formatCell(row[column.key])))}</button>
              {:else}{$locale.read((formatCell(row[column.key],['media','kind'].includes(column.key)?'media':column.format,column.key)))}{/if}
              {#if compactTrack&&column.key==='title'}{#if row.artist}<div class="table-track-sub">{$locale.read((formatCell(row.artist)))}</div>{/if}{#if row.album}<div class="table-track-sub">{$locale.read((formatCell(row.album)))}</div>{/if}{/if}
            </td>
          {/each}
          {#if tracks || selectList || onDetail}
            <td class="action-cell">
              {#if selectList && typeof row.listId === 'number'}
                <button class="text-button" data-playlist-action={row.listId} onclick={e => selectList?.(row.listId as number,row,e.currentTarget)}>{$locale.t("ui.data-table.006")} <Icon name="chevron" size={14}/></button>
              {:else}
                {#if onDetail&&targetFor(row)}<button class="detail-launch text-button" aria-label={String(row.title??row.artist??row.album??$locale.t("ui.data-table.007"))+$locale.t("ui.data-table.008")} onclick={e=>onDetail?.(targetFor(row)!,row,e.currentTarget)}><Icon name="info" size={15}/>{$locale.t("ui.data-table.009")}</button>{/if}
                {#if tracks}<TrackActions {row} {onError} {onFind}/>{/if}
              {/if}
            </td>
          {/if}
        </tr>
      {/each}
    </tbody>
  </table>
</div>
