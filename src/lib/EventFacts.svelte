<script lang="ts">
  import {formatCell,type Column,type Row} from './model';
  export let row:Row;
  export let columns:Column[]=[];
  const allowed=new Set(['at','ts','title','artist','album','media','ms','skipped','shuffle','offline','platform','reason_start','reason_end','source']);
  const preferred:Column[]=[{key:'at',label:'再生日時（JST）'},{key:'title',label:'曲名'},{key:'artist',label:'名義'},{key:'album',label:'アルバム'},{key:'media',label:'種別',format:'media'},{key:'ms',label:'再生時間',format:'duration'},{key:'platform',label:'再生環境'},{key:'skipped',label:'スキップ',format:'boolean'},{key:'shuffle',label:'シャッフル',format:'boolean'},{key:'offline',label:'オフライン',format:'boolean'},{key:'reason_start',label:'開始理由'},{key:'reason_end',label:'終了理由'},{key:'source',label:'記録元'}];
  $: facts=[...preferred,...columns.filter(c=>allowed.has(c.key)&&!preferred.some(x=>x.key===c.key))].filter(c=>row[c.key]!==undefined&&row[c.key]!==null&&row[c.key]!=='');
</script>
{#if facts.length}<dl class="detail-facts">{#each facts as c}<div><dt>{c.label}</dt><dd>{formatCell(row[c.key],c.format)}{#if c.format==='duration'&&typeof row[c.key]==='number'}<small>{row[c.key]} ms</small>{/if}</dd></div>{/each}</dl>{:else}<p class="subtle">この再生の追加情報は記録されていません。</p>{/if}
