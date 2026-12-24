<script lang="ts">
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
    if(fromOfficial)return '公式 '+String(r.rank??i+1)+'位';
    const view=targetFor(r)?.view;
    const kind=entityUri(r.uri)?r.uri.split(':')[1]:'';
    return view==='track_detail'||kind==='track'?'名称不明の曲':view==='artist_detail'||kind==='artist'?'名称不明のアーティスト':view==='album_detail'||kind==='album'?'名称不明のアルバム':'名称不明の記録';
  }
  $: known=rows.filter(r=>!official||(typeof r.name==='string'&&r.name.trim())||entityUri(r.uri));
  $: missing=rows.filter(r=>!r.name).length;
  $: showing=extended?known:known.slice(0,5);
</script>
<section class="review-rank">
  <div class="review-rank-head"><h3>{title}</h3>{#if known.length}<span>{known.length} 件</span>{/if}</div>
  {#if showing.length}<ol>
    {#each showing as r,i}
      <li>
        <span class="review-rank-number">{r.rank??i+1}</span>
        <div class="review-rank-main">
          {#if onDetail&&targetFor(r)}<button class="review-name" title="端末内の詳細を開く" onclick={e=>onDetail?.(targetFor(r)!,r,e.currentTarget)}>{rankName(r,i,official)}</button>{:else}<strong>{rankName(r,i,official)}</strong>{/if}
          {#if r.artist}<small>{r.artist}</small>{/if}
          {#if official&&sourceName(r.source)}<span class="review-source">{sourceName(r.source)}</span>{/if}
        </div>
        <div class="review-rank-right">{#if typeof r.ms==='number'}<strong>{duration(r.ms)}</strong>{:else if typeof r.value==='number'}<strong>{number(r.value)}</strong>{/if}{#if typeof r.plays==='number'}<small>{number(r.plays)} 回</small>{/if}<EntityButton uri={r.uri} title={rankName(r,i,official)} label="Spotify" {onError}/></div>
      </li>
    {/each}
  </ol>{:else}<p class="subtle review-none">{official?'表示できる名称はありません。':'該当する履歴はありません。'}</p>{/if}
  {#if missing}<p class="subtle review-none">名称未提供 {missing} 件。利用できる識別ID・順位は表示しています。</p>{/if}
  {#if known.length>5}<button class="text-button compact" onclick={()=>extended=!extended}>{extended?'上位5件に戻す':'すべて表示'}</button>{/if}
</section>
