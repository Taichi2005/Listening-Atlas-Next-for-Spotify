<script lang="ts">
  import {onDestroy,untrack} from 'svelte';
  import {query} from './bridge';
  import Icon from './Icon.svelte';
  import Stats from './Stats.svelte';
  import Empty from './Empty.svelte';
  import TimelineRail from './TimelineRail.svelte';
  import TimelinePlot from './TimelinePlot.svelte';
  import {number,duration,titleText,type Row} from './model';
  import {targetFor,type DetailOpen} from './detail';
  import {type Bucket,type DayRange,type Grain,type TimelineResult,validRange,clampRange,equalRange,dayEpoch,epochDay,daysIn,DAY,grainLabel,rangeText,bucketLabel,preciseDuration} from './timeline';
  interface Props {profileId:string;from:string;to:string;media:string;dark:boolean;refreshId:number;onDetail?:DetailOpen;onDiscovery?:()=>void}
  let {profileId,from,to,media,dark,refreshId,onDetail,onDiscovery}:Props=$props();
  interface Selection {range:DayRange;grain:Grain;month?:string}
  interface Scope {id:string;opts:Record<string,unknown>}
  let activeScope=$state<Scope>({id:'',opts:{}});
  let data=$state<TimelineResult|null>(null);
  let selection=$state<Selection|null>(null);
  let confirmed=$state<Selection|null>(null);
  let trail=$state<Selection[]>([]);
  let loading=$state(false);
  let error=$state('');
  let rangeError=$state('');
  let draftFrom=$state('');
  let draftTo=$state('');
  let draftGrain=$state<Grain>('month');
  let drillKey=$state('');
  let preview=$state<DayRange|null>(null);
  let seq=0;
  let disposed=false;
  let zoomTimer:ReturnType<typeof setTimeout>|undefined;
  const cancelled=()=>{clearTimeout(zoomTimer);zoomTimer=undefined;preview=null;};
  const copy=(s:Selection):Selection=>({range:{...s.range},grain:s.grain,...(s.month?{month:s.month}:{})});
  $effect(()=>{
    const id=profileId,begin=from,end=to,kind=media,refresh=refreshId;
    const opts:Record<string,unknown>={};
    if(begin)opts.from=begin;if(end)opts.to=end;if(kind)opts.media=kind;
    untrack(()=>resetScope({id,opts},refresh));
  });
  onDestroy(()=>{disposed=true;seq++;clearTimeout(zoomTimer);});
  function resetScope(scope:Scope,_revision:number){
    seq++;cancelled();activeScope=scope;data=null;selection=null;confirmed=null;trail=[];error='';rangeError='';draftFrom='';draftTo='';draftGrain='month';drillKey='';
    if(scope.id)void load(scope,null);
  }
  async function load(scope:Scope,target:Selection|null){
    const request=++seq;
    if(!scope.id)return;
    loading=true;error='';
    try{
      const initialGrain:Grain=scope.opts.from||scope.opts.to?'auto':'month';
      const opts={...scope.opts,grain:target?.grain??initialGrain,...(target?{rangeFrom:target.range.from,rangeTo:target.range.to,...(target.month?{month:target.month}:{})}:{})};
      const next=await query(scope.id,'timeline',opts) as TimelineResult;
      if(disposed||request!==seq)return;
      if(!next||next.view!=='timeline'||!Array.isArray(next.rail)||!Array.isArray(next.rows)||!Array.isArray(next.summary)||!['month','week','day'].includes(next.grain))throw new Error('Invalid timeline');
      if(next.domain!==null&&(!validRange(next.domain)||!validRange(next.range)))throw new Error('Invalid timeline range');
      data=next;
      if(next.range){
        selection={range:{...next.range},grain:target?.grain??initialGrain,...(target?.month?{month:target.month}:{})};
        confirmed=copy(selection);draftFrom=next.range.from;draftTo=next.range.to;draftGrain=selection.grain;
      }else{selection=null;confirmed=null;draftFrom='';draftTo='';}
      drillKey=next.grain!=='day'?next.rows[0]?.key??'':'';
      rangeError='';
    }catch{
      if(!disposed&&request===seq)error='時系列を集計できませんでした。条件を確認して再試行してください。';
    }finally{if(!disposed&&request===seq)loading=false;}
  }
  function commit(range:DayRange,grain:Grain,month?:string,remember=true){
    cancelled();
    if(!data?.domain)return;
    const clamped=clampRange(range,data.domain);
    if(!clamped){rangeError='全域と重なる日付範囲を指定してください。';return;}
    if(grain==='day'&&daysIn(clamped)>62||grain==='week'&&daysIn(clamped)>126)grain='auto';
    if(selection&&equalRange(selection.range,clamped)&&selection.grain===grain&&selection.month===month&&!error)return;
    if(remember&&confirmed){const last=trail[trail.length-1];if(!last||!equalRange(last.range,confirmed.range)||last.grain!==confirmed.grain||last.month!==confirmed.month)trail=[...trail.slice(-19),copy(confirmed)];}
    selection={range:clamped,grain,...(month?{month}:{})};
    draftFrom=clamped.from;draftTo=clamped.to;draftGrain=grain;
    rangeError='';
    void load(activeScope,copy(selection));
  }
  function zoom(range:DayRange){
    clearTimeout(zoomTimer);
    if(!data?.domain)return;
    preview=range;
    zoomTimer=setTimeout(()=>{
      if(selection&&equalRange(selection.range,range)){preview=null;return;}
      commit(range,'auto');
    },180);
  }
  function drill(row:Bucket){
    if(data?.grain==='day'||loading||preview)return;
    commit({from:row.from,to:row.to},'day',data?.grain==='month'?row.key:undefined);
  }
  function drillSelected(){
    const row=data?.rows.find(r=>r.key===drillKey);
    if(row)drill(row);
  }
  function resetRange(){if(data?.domain)commit(data.domain,activeScope.opts.from||activeScope.opts.to?'auto':'month');}
  function previousRange(){
    const previous=trail[trail.length-1];if(!previous||loading)return;
    trail=trail.slice(0,-1);commit(previous.range,previous.grain,previous.month,false);
  }
  function newestDays(days:number){
    if(!data?.domain)return;
    const end=data.domain.to;
    const start=epochDay(dayEpoch(end)-(days-1)*DAY);
    const range=clampRange({from:start,to:end},data.domain);
    if(range)commit(range,'auto');
    else rangeError='選択した全域内に表示できる日付がありません。';
  }
  function submitRange(event:SubmitEvent){
    event.preventDefault();cancelled();
    const range={from:draftFrom,to:draftTo};
    if(!validRange(range)){rangeError='開始日と終了日を正しく指定してください。';return;}
    const domain=data?.domain;
    if(!domain||range.from<domain.from||range.to>domain.to){rangeError='全域に含まれる日付を指定してください。';return;}
    if(draftGrain==='day'&&daysIn(range)>62||draftGrain==='week'&&daysIn(range)>126){rangeError='この範囲は自動粒度（月別または週別）で表示してください。';return;}
    commit(range,draftGrain);
  }
  function retry(){if(selection)void load(activeScope,copy(selection));else void load(activeScope,null);}
  let dayCount=$derived(validRange({from:draftFrom,to:draftTo})?daysIn({from:draftFrom,to:draftTo}):0);
</script>
{#if !data && loading}
  <div class="panel loading-panel" role="status"><span class="spinner"></span>月別の再生時間を集計しています…</div>
{:else if !data && error}
  <div class="panel"><Empty icon="info" title="時系列を読み込めませんでした" text={error}><button class="outline-button" onclick={retry}>再試行</button></Empty></div>
{:else if data && (!data.domain||!data.range)}
  <div class="panel"><Empty icon="folder" title="該当する記録はありません" text="取り込んだ履歴の範囲がまだありません。ZIPの取り込みや期間の条件を確認してください。"/></div>
{:else if data?.domain && data.range}
  <section class="timeline-summary" aria-label="選択範囲の集計">
    <div class="timeline-summary-head"><span class="eyebrow">SELECTION / 選択範囲の集計</span><strong>{rangeText(data.range)}（JST）</strong><span class="chip">{grainLabel(data.grain)} · {number(daysIn(data.range))}日</span></div>
    <Stats items={data.summary}/>
    {#if data.topTrack||data.topArtist}<div class="overview-leaders">{#each [data.topTrack,data.topArtist] as leader,i}{#if leader}<article class="panel leader-card"><span class="leader-glyph"><Icon name={i===0?'music':'rank'} size={26}/></span><div><small>{i===0?'再生時間 1位の曲':'再生時間 1位の名義'}</small><h3>{titleText(leader)}</h3><p>{String(leader.artist??'')} {typeof leader.ms==='number'?' · '+duration(leader.ms):''}</p></div>{#if onDetail&&targetFor(leader)}<button class="outline-button compact" onclick={e=>onDetail?.(targetFor(leader)!,leader,e.currentTarget,data?.range??undefined)}>聴取詳細へ <Icon name="chevron" size={14}/></button>{/if}</article>{/if}{/each}</div>{/if}
    {#if data.coverageSources?.length}<details class="panel coverage-sources"><summary>通常・拡張履歴の収録範囲（非加算）</summary>{#each data.coverageSources as s}<p><strong>{s.source==='extended'?'拡張履歴':'通常履歴'}</strong><span>{s.firstAt??'—'} ～ {s.lastAt??'—'} · 全 {number(s.events)} 件 / 選択範囲 {number(s.selectedEvents)} 件</span></p>{/each}<small>資料間で重複があり、件数を足し合わせません。</small></details>{/if}
    {#if onDiscovery}<button class="text-button compact overview-discovery" onclick={onDiscovery}><Icon name="discover" size={16}/>聴取記録から発掘へ <Icon name="chevron" size={14}/></button>{/if}
  </section>
  <section class="panel timeline-panel" aria-label="再生時間の時系列">
    <div class="timeline-title"><div><span class="eyebrow">TIMELINE / 時系列</span><h2>{grainLabel(data.grain)}の再生時間</h2><p class="subtle">{rangeText(data.range)}（JST） · {data.grain==='day'?'日ごとの記録':data.grain==='week'?'週は月曜始まり、範囲端は部分週':'月の棒または月ラベルをクリックすると日別'}</p></div>
      <div class="timeline-tools"><button class="outline-button compact" disabled={!trail.length||loading} onclick={previousRange}><Icon name="left" size={15}/>前の範囲へ</button><button class="outline-button compact" disabled={equalRange(data.range,data.domain)&&selection?.grain===(activeScope.opts.from||activeScope.opts.to?'auto':'month')} onclick={resetRange}><Icon name="refresh" size={15}/>全域に戻す</button></div>
    </div>
    {#if error}<div class="notice" role="alert"><Icon name="info" size={16}/><span>{error}</span><button class="outline-button compact" onclick={retry}>再試行</button></div>{/if}
    {#if loading||preview}<div class="timeline-loading" role="status"><span class="spinner"></span><span>{preview?'選択範囲：'+rangeText(preview):'集計を更新中…'} · グラフは直前の確定範囲</span></div>{/if}
    <TimelinePlot rows={data.rows} grain={data.grain} {dark} onDrill={drill}/>
    <div class="timeline-rule"><Icon name="info" size={15}/><span>不明・観測範囲外は空白、記録なしと0msは詳細表で区別。一部時間不明の棒は既知分だけを表示します。</span></div>
    <TimelineRail rail={data.rail} domain={data.domain} range={data.range} {dark} onRange={zoom}/>
    <form class="timeline-range-form" onsubmit={submitRange}>
      <div class="filter-group"><label for="tl-start">開始日（JST）</label><input id="tl-start" type="date" min={data.domain.from} max={data.domain.to} bind:value={draftFrom}/></div>
      <div class="filter-group"><label for="tl-end">終了日（JST）</label><input id="tl-end" type="date" min={data.domain.from} max={data.domain.to} bind:value={draftTo}/></div>
      <div class="filter-group"><label for="tl-grain">粒度</label><select id="tl-grain" bind:value={draftGrain}><option value="auto">自動（範囲に応じて）</option><option value="month">月別</option><option value="week" disabled={!dayCount||dayCount>126}>週別</option><option value="day" disabled={!dayCount||dayCount>62}>日別</option></select></div>
      <button type="submit" class="primary-button compact">範囲を表示</button>
    </form>
    <div class="timeline-quick">
      <button class="text-button compact" onclick={()=>newestDays(30)}>全域末尾30日</button><span class="subtle">表示全域の終了日を基準に表示</span>
      {#if data.grain!=='day'&&data.rows.length}
        <div class="filter-group timeline-drill"><label for="tl-drill">{data.grain==='month'?'月を選択':'週を選択'}</label><select id="tl-drill" bind:value={drillKey}>{#each data.rows as row}<option value={row.key}>{row.key}</option>{/each}</select><button class="outline-button compact" disabled={!drillKey||loading||Boolean(preview)} onclick={drillSelected}>日別へ</button></div>
      {/if}
    </div>
    {#if rangeError}<p class="error-text" role="alert">{rangeError}</p>{/if}
    {#if data.coverage}<p class="subtle timeline-coverage">取り込まれた履歴の観測範囲：{rangeText(data.coverage)}（JST）。全域レールは現在の期間・種別条件に従います。</p>{/if}
  </section>
  {#if data.note}<div class="data-note"><Icon name="info" size={17}/><p>{data.note}</p></div>{/if}
  <section class="panel results-section" aria-label="時系列の数値詳細">
    <div class="results-head"><div><span class="eyebrow">DETAILS / 明細</span><h2>{grainLabel(data.grain)}の数値詳細</h2><span class="subtle">{rangeText(data.range)}（JST）</span></div><span class="count-pill">{number(data.rows.length)} 期間</span></div>
    {#if data.rows.length}
      <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      <div class="table-scroll timeline-table" tabindex="0" role="region" aria-label="月・週・日別の正確な数値表">
        <table><thead><tr><th scope="col">期間</th><th scope="col">対象日（JST）</th><th scope="col" class="num">再生時間</th><th scope="col" class="num">再生回数</th><th scope="col" class="num">履歴</th><th scope="col" class="num">0ms</th><th scope="col" class="num">時間不明</th><th scope="col">状態</th>{#if data.grain!=='day'}<th scope="col">詳細</th>{/if}</tr></thead>
          <tbody>{#each data.rows as row}<tr>
            <td class="primary-cell">{row.key}</td><td>{row.from} ～ {row.to}</td>
            <td class="num">{preciseDuration(row.ms)}{#if row.ms!==null}<small class="exact-ms">{number(row.ms)} ms</small>{/if}</td>
            <td class="num">{number(row.plays)}</td><td class="num">{number(row.events)}</td><td class="num">{number(row.zero)}</td><td class="num">{number(row.missing)}</td><td>{bucketLabel(row)}</td>
            {#if data.grain!=='day'}<td><button class="text-button" aria-label={row.key+' を日別へ'} disabled={loading||Boolean(preview)} onclick={()=>drill(row)}>日別へ <Icon name="chevron" size={13}/></button></td>{/if}
          </tr>{/each}</tbody></table>
      </div>
    {:else}<div class="empty"><p>選択範囲に該当する集計行がありません。</p></div>{/if}
  </section>
{/if}
