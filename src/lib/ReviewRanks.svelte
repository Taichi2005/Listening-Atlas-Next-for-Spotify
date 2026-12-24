<script lang="ts">
  import {locale,message as messageKey,setLanguage,languageOptions} from "./i18n";

  import {duration,number} from './model';
  import {targetFor,entityUri,type DetailOpen} from './detail';
  import EntityButton from './EntityButton.svelte';
  import {sourceName,type ReviewRank} from './yearReview';
  export let title:string;
  export let rows:ReviewRank[]=[];
  export let official=false;
  export let onDetail:DetailOpen|undefined=undefined;
  export let onError:(message:string)=>void=()=>{};
  let extended=false;
  function rankName(r:ReviewRank,i:number,fromOfficial:boolean):string {
    if(typeof r.name==='string'&&r.name.trim())return r.name;
    if(fromOfficial)return $locale.t("ui.review-ranks.001")+String(r.rank??i+1)+$locale.t("ui.review-ranks.002");
    const view=targetFor(r)?.view;
    const kind=entityUri(r.uri)?r.uri.split(':')[1]:'';
    return view==='track_detail'||kind==='track'?$locale.t("ui.review-ranks.003"):view==='artist_detail'||kind==='artist'?$locale.t("ui.review-ranks.004"):view==='album_detail'||kind==='album'?$locale.t("ui.review-ranks.005"):$locale.t("ui.review-ranks.006");
  }
  $: known=rows.filter(r=>!official||(typeof r.name==='string'&&r.name.trim())||entityUri(r.uri));
  $: missing=rows.filter(r=>!r.name).length;
  $: showing=extended?known:known.slice(0,5);
</script>
<section class="review-rank">
  <div class="review-rank-head"><h3>{title}</h3>{#if known.length}<span>{known.length} {$locale.t("ui.app.169")}</span>{/if}</div>
  {#if showing.length}<ol>
    {#each showing as r,i}
      <li>
        <span class="review-rank-number">{r.rank??i+1}</span>
        <div class="review-rank-main">
          {#if onDetail&&targetFor(r)}<button class="review-name" title={$locale.t("ui.review-ranks.007")} onclick={e=>onDetail?.(targetFor(r)!,r,e.currentTarget)}>{$locale.read((rankName(r,i,official)))}</button>{:else}<strong>{$locale.read((rankName(r,i,official)))}</strong>{/if}
          {#if r.artist}<small>{r.artist}</small>{/if}
          {#if official&&sourceName(r.source)}<span class="review-source">{$locale.read((sourceName(r.source)))}</span>{/if}
        </div>
        <div class="review-rank-right">{#if typeof r.ms==='number'}<strong>{$locale.read((duration(r.ms)))}</strong>{:else if typeof r.value==='number'}<strong>{$locale.read((number(r.value)))}</strong>{/if}{#if typeof r.plays==='number'}<small>{$locale.read((number(r.plays)))} {$locale.t("ui.detail-dialog.024")}</small>{/if}<EntityButton uri={r.uri} title={$locale.read((rankName(r,i,official)))} label="Spotify" {onError}/></div>
      </li>
    {/each}
  </ol>{:else}<p class="subtle review-none">{official?$locale.t("ui.review-ranks.008"):$locale.t("ui.review-ranks.009")}</p>{/if}
  {#if missing}<p class="subtle review-none">{$locale.t("ui.review-ranks.010")} {missing} {$locale.t("ui.review-ranks.011")}</p>{/if}
  {#if known.length>5}<button class="text-button compact" onclick={()=>extended=!extended}>{extended?$locale.t("ui.review-ranks.012"):$locale.t("ui.review-ranks.013")}</button>{/if}
</section>
