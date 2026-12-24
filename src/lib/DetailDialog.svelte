<script lang="ts">
  import {onMount,onDestroy,tick,untrack} from 'svelte';
  import {query} from './bridge';
  import {duration,number,formatCell,titleText,type Row} from './model';
  import {detailLabel,identityText,validTarget,targetFor,type DetailTarget,type DetailResult} from './detail';
  import Icon from './Icon.svelte';
  import EntityButton from './EntityButton.svelte';
  import EventFacts from './EventFacts.svelte';
  import TechnicalChart from './TechnicalChart.svelte';
  import type {TechnicalChartSpec} from './technical';
  interface Props {profileId:string;initial:DetailTarget;initialName:string;from:string;to:string;media?:string;dark:boolean;onClose:()=>void}
  let {profileId,initial,initialName,from,to,media='',dark,onClose}:Props=$props();
  let dialog:HTMLDialogElement;
  let body:HTMLDivElement;
  let target=$state<DetailTarget>(untrack(()=>initial));
  let trail=$state<{target:DetailTarget;all:boolean;offset:number;search:string;sort:string;scroll:number;focus:string}[]>([]);
  let data=$state<DetailResult|null>(null);
  let event=$state<DetailResult|null>(null);
  let loading=$state(true),eventLoading=$state(false),error=$state(''),eventError=$state(''),message=$state('');
  let all=$state(untrack(()=>!from&&!to)),offset=$state(0),search=$state(''),sort=$state('newest');
  let seq=0,eventSeq=0,disposed=false;
  const limit=30;
  let title=$derived(data?.subject?.title||data?.subject?.artist||data?.subject?.album||titleText(data?.event??{})||initialName);
  let chartSpec=$derived(makeChart(data?.monthly??[]));
  function makeChart(rows:Row[]):TechnicalChartSpec|null{
    if(!rows.length)return null;
    return {id:'detail-months',title:'月ごとの再生時間',kind:'bar',unit:'分',note:'値は選択期間内の記録。欠測は空白、時間不明を0にしません。',truncated:false,series:[{key:'ms',label:'再生時間',points:rows.map(r=>({label:String(r.key??''),value:typeof r.ms==='number'?r.ms/60000:null,observed:Math.max(0,Number(r.events??0)-Number(r.missing??0)),eligible:Number(r.events??0),missing:Number(r.missing??0)}))}]};
  }
  onMount(()=>{dialog.showModal();void load(true);});
  onDestroy(()=>{disposed=true;seq++;eventSeq++;});
  function scope(){return {...(all?{}:{...(from?{from}:{}),...(to?{to}:{})}),...(media&&!target.opts.media?{media}:{})};}
  async function load(resetEvent=false){
    const request=++seq,selected=target;
    loading=true;error='';message='';
    if(resetEvent){eventSeq++;event=null;eventError='';}
    const options=selected.view==='play_detail'?selected.opts:{...selected.opts,...scope(),offset,limit,sort,...(search.trim()?{q:search.trim()}:{})};
    const detailPromise=query(profileId,selected.view,options);
    const eventId=selected.view==='track_detail'?selected.opts.eventId:undefined;
    if(resetEvent&&typeof eventId==='number'){
      eventLoading=true;const eventRequest=eventSeq;
      void query(profileId,'play_detail',{id:eventId}).then(r=>{if(!disposed&&eventRequest===eventSeq)event=r as DetailResult;}).catch(()=>{if(!disposed&&eventRequest===eventSeq)eventError='該当の再生記録を取得できませんでした。';}).finally(()=>{if(!disposed&&eventRequest===eventSeq)eventLoading=false;});
    }else if(resetEvent)eventLoading=false;
    try{
      const next=await detailPromise as DetailResult;
      if(disposed||request!==seq)return;
      if(!next||!Array.isArray(next.rows)||!Array.isArray(next.columns))throw new Error('Invalid detail');
      data=next;
    }catch{if(!disposed&&request===seq)error='詳細を読み込めませんでした。条件を確認して再試行してください。';}
    finally{if(!disposed&&request===seq)loading=false;}
  }
  async function go(next:DetailTarget){
    if(loading||sameTarget(next))return;
    const focused=document.activeElement as HTMLElement|null;
    trail=[...trail.slice(-19),{target:{view:target.view,opts:{...target.opts}},all,offset,search,sort,scroll:body?.scrollTop??0,focus:focused?.getAttribute('aria-label')||focused?.textContent?.trim()||''}];target=next;offset=0;search='';data=null;await tick();body?.scrollTo(0,0);void load(true);
  }
  async function back(){
    const previous=trail.at(-1);if(!previous||loading)return;
    trail=trail.slice(0,-1);target=previous.target;all=previous.all;offset=previous.offset;search=previous.search;sort=previous.sort;data=null;await load(true);await tick();body?.scrollTo(0,previous.scroll);
    const focus=[...dialog.querySelectorAll<HTMLButtonElement>('button')].find(b=>(b.getAttribute('aria-label')||b.textContent?.trim())===previous.focus);focus?.focus({preventScroll:true});
  }
  function sameTarget(next:DetailTarget){if(next.view!==target.view)return false;if(next.view==='track_detail'&&next.opts.uri&&data?.subject?.uri===next.opts.uri)return true;if(next.view==='artist_detail'||next.view==='album_detail')return next.opts.artist===target.opts.artist&&next.opts.album===target.opts.album&&next.opts.media===target.opts.media;return JSON.stringify(next.opts)===JSON.stringify(target.opts);}
  function detailRow(row:Row){const next=targetFor(row);if(next)void go(next);}
  function playRow(row:Row){if(typeof row.id==='number'&&Number.isSafeInteger(row.id)&&row.id>0)void go({view:'play_detail',opts:{id:row.id}});}
  function setAll(value:boolean){if(all===value||loading)return;all=value;offset=0;void load();}
  function filter(e:SubmitEvent){e.preventDefault();offset=0;void load();}
  function dismiss(){dialog.close();}
  const fmt=(v:unknown)=>typeof v==='number'?number(v):v==null?'—':String(v);
  const categoryNames:Record<string,string>={platform:'再生環境',reasonStart:'開始理由',reasonEnd:'終了理由',skipped:'スキップ',shuffle:'シャッフル',offline:'オフライン',tracks:'曲',artists:'アーティスト',albums:'アルバム'};
</script>
<dialog class="detail-dialog" bind:this={dialog} aria-labelledby="detail-title" onclose={onClose}>
  <header class="detail-header"><div><span class="eyebrow">LISTENING DETAIL / 端末内データ</span><h2 id="detail-title">{detailLabel(target.view)}</h2><p>{data?.subject?.title||data?.subject?.artist||data?.subject?.album||(data?.event?titleText(data.event):initialName)}</p></div><div class="detail-header-actions">{#if trail.length}<button class="outline-button" disabled={loading} onclick={back}><Icon name="left" size={16}/>前の詳細へ</button>{/if}<button class="outline-button" onclick={dismiss}><Icon name="close" size={16}/>元の画面へ</button></div></header>
  <div class="detail-body" bind:this={body}>
    {#if loading&&!data}<div class="loading-panel"><span class="spinner"></span>詳細を集計しています…</div>{/if}
    {#if error}<div class="notice" role="alert"><Icon name="info" size={17}/><span>{error}</span><button class="outline-button compact" onclick={()=>load(true)}>再試行</button></div>{/if}
    {#if message}<div class="notice" role="status">{message}</div>{/if}
    {#if data}
      {#if target.view==='play_detail'}
        <section class="detail-block"><h3>この再生の記録</h3>{#if data.event}<EventFacts row={data.event} columns={data.columns}/>{:else}<p class="subtle">指定した再生記録はありません。</p>{/if}
          {#if validTarget(data.target)}<button class="primary-button" onclick={()=>go(validTarget(data?.target)!)}>曲全体の詳細 <Icon name="chevron" size={15}/></button>{/if}
        </section>
      {:else}
        <div class="detail-identity"><div class="detail-identity-icon"><Icon name="music" size={30}/></div><div><h3>{data.subject?.title||data.subject?.artist||data.subject?.album||initialName}</h3><p>{[data.subject?.artist,data.subject?.album].filter(Boolean).join(' · ')}</p><span class="subtle">{identityText(data.subject?.identity)}</span>{#if data.subject?.evidence}<p class="subtle">{data.subject.evidence}</p>{/if}</div><EntityButton uri={data.subject?.uri} title={data.subject?.title??initialName} onError={m=>message=m}/></div>
        <div class="detail-scope"><div><strong>集計範囲</strong><p class="subtle">{all?'全期間（取り込んだ履歴）':[from||'開始日指定なし',to||'終了日指定なし'].join(' ～ ')+' JST'}</p></div><div class="segmented"><button class:chosen={!all} disabled={!from&&!to||loading} onclick={()=>setAll(false)}>元の期間</button><button class:chosen={all} disabled={loading} onclick={()=>setAll(true)}>全期間</button></div></div>
        {#if data.stats}
          <div class="detail-stat-grid">
            <div class="detail-stat"><span>再生時間</span><strong>{typeof data.stats.ms==='number'?duration(data.stats.ms):'—'}</strong></div>
            <div class="detail-stat"><span>再生回数</span><strong>{fmt(data.stats.plays)} 回</strong><small>30秒以上 {fmt(data.stats.plays30)} 回</small></div>
            <div class="detail-stat"><span>再生した日</span><strong>{fmt(data.stats.days)} 日</strong><small>再訪 {fmt(data.stats.revisits)} 日</small></div>
            <div class="detail-stat"><span>最後の再生</span><strong class="detail-date">{data.stats.lastPlayAt??'—'}</strong><small>最初 {data.stats.firstPlayAt??'—'}</small></div>
          </div>
          <dl class="detail-facts detail-facts-compact"><div><dt>集計元</dt><dd>{data.stats.sourceLabel??'取り込んだ履歴'}</dd></div><div><dt>履歴記録</dt><dd>{fmt(data.stats.events)} 件</dd></div><div><dt>0ms記録</dt><dd>{fmt(data.stats.zero)} 件</dd></div><div><dt>時間不明</dt><dd>{fmt(data.stats.missing)} 件</dd></div><div><dt>保存曲</dt><dd>{data.stats.saved==null?'未確認':data.stats.saved?'保存済み':'取込資料に一致なし'}</dd></div><div><dt>収録プレイリスト</dt><dd>{fmt(data.stats.playlistCount)}</dd></div><div><dt>初回記録</dt><dd>{data.stats.firstAt??'—'}</dd></div><div><dt>最終記録</dt><dd>{data.stats.lastAt??'—'}</dd></div>{#if data.subject?.uri}<div><dt>曲・作品の識別URI</dt><dd><code>{data.subject.uri}</code></dd></div>{/if}</dl>
          {#if !all&&data.lifetimeStats}<p class="detail-lifetime">全期間参考：再生 {fmt(data.lifetimeStats.plays)} 回 · {typeof data.lifetimeStats.ms==='number'?duration(data.lifetimeStats.ms):'時間不明'} · 最後 {data.lifetimeStats.lastPlayAt??'—'}</p>{/if}
        {/if}
        {#if event||data.selectedEvent||eventLoading||eventError}
          <section class="detail-block"><h3>選択した再生の詳細</h3>{#if eventLoading}<p class="subtle">読込中…</p>{:else if event?.event}<EventFacts row={event.event} columns={event.columns}/>{:else if data.selectedEvent}<EventFacts row={data.selectedEvent} columns={data.columns}/>{:else}<p class="subtle">{eventError||'個別記録はありません。'}</p>{/if}</section>
        {/if}
        {#if chartSpec}<TechnicalChart spec={chartSpec} {dark} compact={true}/>{/if}
        {#if data.subject?.links&&Object.values(data.subject.links).some(validTarget)}
          <section class="detail-block"><h3>関連する詳細</h3><div class="detail-links">{#each Object.entries(data.subject.links) as [kind,value]}{#if validTarget(value)&&!sameTarget(validTarget(value)!)}<button class="outline-button" onclick={()=>go(validTarget(value)!)}>{categoryNames[kind+'s']??kind}の詳細 <Icon name="chevron" size={15}/></button>{/if}{/each}</div></section>
        {/if}
        {#if data.related}
          <div class="detail-related-grid">{#each Object.entries(data.related) as [key,rows]}{#if rows.length}<section class="detail-block"><h3>関連 {categoryNames[key]??key}</h3><ol class="detail-rank">{#each rows.slice(0,10) as row,i}<li><span class="rank-index">{i+1}</span><div><button disabled={!targetFor(row)} class="text-button detail-name" onclick={()=>detailRow(row)}>{titleText(row)}</button><small>{String(row.artist??'')}</small></div><span>{typeof row.ms==='number'?duration(row.ms):'—'}</span></li>{/each}</ol></section>{/if}{/each}</div>
        {/if}
        {#if data.breakdown}
          <details class="detail-block"><summary>再生環境・開始／終了理由などの内訳</summary><div class="detail-breakdowns">{#each Object.entries(data.breakdown) as [key,rows]}{#if rows.length}<div><h4>{categoryNames[key]??key}</h4>{#each rows as row}<p><span>{formatCell(row.label??row.key)}</span><strong>{fmt(row.count)} 件</strong></p>{/each}</div>{/if}{/each}</div></details>
        {/if}
        <section class="detail-block"><div class="detail-history-head"><h3>該当する再生履歴</h3><span class="chip">{number(data.total??0)} 件</span></div>
          <form class="detail-history-filter" onsubmit={filter}><input aria-label="詳細内の履歴検索" placeholder="この履歴を検索" bind:value={search}/><select aria-label="詳細の履歴並び順" bind:value={sort} onchange={()=>{offset=0;void load();}}><option value="newest">新しい順</option><option value="oldest">古い順</option><option value="longest">再生時間順</option></select><button type="submit" class="outline-button compact">検索</button></form>
          {#if data.rows.length}<div class="table-scroll detail-history-table" role="region" aria-label="曲詳細の再生履歴"><table><thead><tr><th>再生日時（JST）</th><th>再生時間</th><th>環境</th><th>記録詳細</th></tr></thead><tbody>{#each data.rows as row}<tr><td>{formatCell(row.at??row.ts)}</td><td>{formatCell(row.ms,'duration')}</td><td>{formatCell(row.platform)}</td><td>{#if typeof row.id==='number'}<button class="text-button" onclick={()=>playRow(row)}>この再生 <Icon name="chevron" size={13}/></button>{/if}</td></tr>{/each}</tbody></table></div>
          <div class="pagination"><span>{number((data.offset??0)+1)}–{number((data.offset??0)+data.rows.length)} / {number(data.total)} 件</span><div><button class="outline-button compact" disabled={loading||offset===0} onclick={()=>{offset=Math.max(0,offset-limit);void load();}}>前へ</button><button class="outline-button compact" disabled={loading||offset+data.rows.length>=data.total} onclick={()=>{offset+=limit;void load();}}>次へ</button></div></div>
          {:else}<p class="subtle">この条件の再生記録はありません。</p>{/if}
        </section>
      {/if}
      {#if data.note}<p class="subtle detail-note">{data.note}</p>{/if}
    {/if}
  </div>
</dialog>
