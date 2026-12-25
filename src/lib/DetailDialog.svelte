<script lang="ts">
  import {locale,message as messageKey,setLanguage,languageOptions} from "./i18n";

  import {onMount,onDestroy,tick,untrack} from 'svelte';
  import {query} from './bridge';
  import {duration,number,formatCell,titleText,type Row} from './model';
  import {detailLabel,identityText,validTarget,targetFor,exactTimeScope,workUri,type DetailTarget,type DetailResult} from './detail';
  import Icon from './Icon.svelte';
  import EntityButton from './EntityButton.svelte';
  import EventFacts from './EventFacts.svelte';
  import TechnicalChart from './TechnicalChart.svelte';
  import type {TechnicalChartSpec} from './technical';
  interface Props {profileId:string;initial:DetailTarget;initialName:string;from:string;to:string;media?:string;fromAt?:string;toAtExclusive?:string;scopeQ?:string;dark:boolean;onClose:()=>void;onStudio?:(period:{from:string;to:string})=>void}
  let {profileId,initial,initialName,from,to,media='',fromAt,toAtExclusive,scopeQ,dark,onClose,onStudio}:Props=$props();
  let dialog:HTMLDialogElement;
  let body:HTMLDivElement;
  let target=$state<DetailTarget>(untrack(()=>initial));
  let trail=$state<{target:DetailTarget;all:boolean;offset:number;search:string;sort:string;scroll:number;focus:string}[]>([]);
  let data=$state<DetailResult|null>(null);
  let event=$state<DetailResult|null>(null);
  let displayData=$derived($locale.localize(data));let displayEvent=$derived($locale.localize(event));
  let loading=$state(true),eventLoading=$state(false),error=$state(''),eventError=$state(''),message=$state('');
  let all=$state(untrack(()=>!from&&!to&&!exactTimeScope(fromAt,toAtExclusive))),offset=$state(0),search=$state(''),sort=$state('newest');
  let seq=0,eventSeq=0,disposed=false;
  const limit=30;
  let title=$derived(data?.subject?.title||data?.subject?.artist||data?.subject?.album||titleText(data?.event??{})||initialName);
  let chartSpec=$derived($locale.read(makeChart(data?.monthly??[])));
  function makeChart(rows:Row[]):TechnicalChartSpec|null{
    if(!rows.length)return null;
    return {id:'detail-months',title:$locale.t("ui.detail-dialog.001"),kind:'bar',unit:$locale.t("ui.detail-dialog.002"),note:$locale.t("ui.detail-dialog.003"),truncated:false,series:[{key:'ms',label:$locale.t("ui.app.132"),points:rows.map(r=>({label:String(r.key??''),value:typeof r.ms==='number'?r.ms/60000:null,observed:Math.max(0,Number(r.events??0)-Number(r.missing??0)),eligible:Number(r.events??0),missing:Number(r.missing??0)}))}]};
  }
  onMount(()=>{dialog.showModal();void load(true);});
  onDestroy(()=>{disposed=true;seq++;eventSeq++;});
    let exact=$derived(exactTimeScope(fromAt,toAtExclusive));
  function scope(){return {...(all?{}:{...(from?{from}:{}),...(to?{to}:{}),...(exact??{}),...(scopeQ?{scopeQ}:{})}),...(media&&!target.opts.media?{media}:{})};}
  function identityOpts(selected:DetailTarget){const opts={...selected.opts};for(const key of ['from','to','fromAt','toAtExclusive','scopeQ'])delete opts[key];return opts;}
  async function load(resetEvent=false){
    const request=++seq,selected=target;
    loading=true;error='';message='';
    if(resetEvent){eventSeq++;event=null;eventError='';}
    const options=selected.view==='play_detail'?{id:selected.opts.id}:{...identityOpts(selected),...scope(),offset,limit,sort,...(search.trim()?{q:search.trim()}:{})};
    const detailPromise=query(profileId,selected.view,options);
    const eventId=selected.view==='track_detail'?selected.opts.eventId:undefined;
    if(resetEvent&&typeof eventId==='number'){
      eventLoading=true;const eventRequest=eventSeq;
      void query(profileId,'play_detail',{id:eventId}).then(r=>{if(!disposed&&eventRequest===eventSeq)event=r as DetailResult;}).catch(()=>{if(!disposed&&eventRequest===eventSeq)eventError=messageKey("ui.detail-dialog.004");}).finally(()=>{if(!disposed&&eventRequest===eventSeq)eventLoading=false;});
    }else if(resetEvent)eventLoading=false;
    try{
      const next=await detailPromise as DetailResult;
      if(disposed||request!==seq)return;
      if(!next||!Array.isArray(next.rows)||!Array.isArray(next.columns))throw new Error('Invalid detail');
      data=next;
    }catch{if(!disposed&&request===seq)error=messageKey("ui.detail-dialog.005");}
    finally{if(!disposed&&request===seq)loading=false;}
  }
  async function go(next:DetailTarget){
    if(loading||sameTarget(next))return;
    const focused=document.activeElement as HTMLElement|null;
    trail=[...trail.slice(-19),{target:{view:target.view,opts:{...target.opts}},all,offset,search,sort,scroll:body?.scrollTop??0,focus:focused?.dataset.detailFocus??''}];target=next;offset=0;search='';data=null;await tick();body?.scrollTo(0,0);void load(true);
  }
  async function back(){
    const previous=trail.at(-1);if(!previous||loading)return;
    trail=trail.slice(0,-1);target=previous.target;all=previous.all;offset=previous.offset;search=previous.search;sort=previous.sort;data=null;await load(true);await tick();body?.scrollTo(0,previous.scroll);
    const focus=[...dialog.querySelectorAll<HTMLButtonElement>('button')].find(b=>previous.focus!==''&&b.dataset.detailFocus===previous.focus);(focus??dialog.querySelector<HTMLElement>('#detail-title'))?.focus({preventScroll:true});
  }
  function sameTarget(next:DetailTarget){if(next.view!==target.view)return false;if(next.view==='track_detail'&&next.opts.uri&&data?.subject?.uri===next.opts.uri)return true;if(next.view==='artist_detail'||next.view==='album_detail')return next.opts.artist===target.opts.artist&&next.opts.album===target.opts.album&&next.opts.media===target.opts.media;return JSON.stringify(next.opts)===JSON.stringify(target.opts);}
  function detailRow(row:Row){const next=targetFor(row);if(next)void go(next);}
  function playRow(row:Row){if(typeof row.id==='number'&&Number.isSafeInteger(row.id)&&row.id>0)void go({view:'play_detail',opts:{id:row.id}});}
  function setAll(value:boolean){if(all===value||loading)return;all=value;offset=0;void load();}
  function filter(e:SubmitEvent){e.preventDefault();offset=0;void load();}
  function dismiss(){dialog.close();}
  const fmt=(v:unknown)=>typeof v==='number'?number(v):v==null?'—':String(v);
  const categoryNames:Record<string,string>=$derived({platform:$locale.t("ui.detail-dialog.006"),reasonStart:$locale.t("ui.detail-dialog.007"),reasonEnd:$locale.t("ui.detail-dialog.008"),skipped:$locale.t("ui.detail-dialog.009"),shuffle:$locale.t("ui.detail-dialog.010"),offline:$locale.t("ui.detail-dialog.011"),tracks:$locale.t("ui.app.127"),artists:$locale.t("ui.app.128"),albums:$locale.t("ui.app.129")});
</script>
<dialog class="detail-dialog" bind:this={dialog} aria-labelledby="detail-title" onclose={onClose}>
  <header class="detail-header"><div><span class="eyebrow">{$locale.t("ui.detail-dialog.012")}</span><h2 id="detail-title" tabindex="-1">{$locale.read((detailLabel(target.view)))}</h2><p>{$locale.read((displayData?.subject?.title||displayData?.subject?.artist||displayData?.subject?.album||(displayData?.event?titleText(displayData.event):initialName)))}</p></div><div class="detail-header-actions">{#if onStudio&&(!exact||all)}<button class="outline-button" onclick={()=>onStudio?.({from:all?"":from,to:all?"":to})}><Icon name="studio" size={16}/>{$locale.t("ui.next.studio.entry")}</button>{/if}{#if trail.length}<button class="outline-button" disabled={loading} onclick={back}><Icon name="left" size={16}/>{$locale.t("ui.detail-dialog.013")}</button>{/if}<button class="outline-button" onclick={dismiss}><Icon name="close" size={16}/>{$locale.t("ui.detail-dialog.014")}</button></div></header>
  <div class="detail-body" bind:this={body}>
    {#if loading&&!displayData}<div class="loading-panel"><span class="spinner"></span>{$locale.t("ui.detail-dialog.015")}</div>{/if}
    {#if error}<div class="notice" role="alert"><Icon name="info" size={17}/><span>{$locale.text(error)}</span><button class="outline-button compact" onclick={()=>load(true)}>{$locale.t("ui.app.016")}</button></div>{/if}
    {#if message}<div class="notice" role="status">{$locale.text(message)}</div>{/if}
    {#if displayData}
      {#if target.view==='play_detail'}
        <section class="detail-block"><h3>{$locale.t("ui.detail-dialog.016")}</h3>{#if displayData.event}<EventFacts row={displayData.event} columns={displayData.columns}/>{:else}<p class="subtle">{$locale.t("ui.detail-dialog.017")}</p>{/if}
          {#if validTarget(displayData.target)&&(!exact||workUri(displayData.event?.uri))}<button class="primary-button" data-detail-focus="record-track" onclick={()=>go(validTarget(displayData?.target)!)}>{$locale.t("ui.detail-dialog.018")} <Icon name="chevron" size={15}/></button>{/if}
        </section>
      {:else}
        <div class="detail-identity"><div class="detail-identity-icon"><Icon name="music" size={30}/></div><div><h3>{displayData.subject?.title||displayData.subject?.artist||displayData.subject?.album||initialName}</h3><p>{[displayData.subject?.artist,displayData.subject?.album].filter(Boolean).join(' · ')}</p><span class="subtle">{$locale.read((identityText(displayData.subject?.identity)))}</span>{#if displayData.subject?.evidence}<p class="subtle">{displayData.subject.evidence}</p>{/if}</div><EntityButton uri={displayData.subject?.uri} title={displayData.subject?.title??initialName} onError={m=>message=m}/></div>
        <div class="detail-scope"><div><strong>{$locale.t("ui.detail-dialog.019")}</strong><p class="subtle">{#if !all&&exact}<span class="detail-exact-range">{$locale.date(exact.fromAt)} — {$locale.date(exact.toAtExclusive)}<br/>{$locale.t("ui.day.halfOpen")}</span>{:else}{all?$locale.t("ui.detail-dialog.020"):[from?$locale.date(from):$locale.t("ui.detail-dialog.021"),to?$locale.date(to):$locale.t("ui.detail-dialog.022")].join(' ～ ')+' JST'}{/if}</p></div><div class="segmented"><button class:chosen={!all} disabled={!from&&!to&&!exact||loading} onclick={()=>setAll(false)}>{$locale.t("ui.detail-dialog.023")}</button><button class:chosen={all} disabled={loading} onclick={()=>setAll(true)}>{$locale.t("ui.app.103")}</button></div></div>
        {#if displayData.stats}
          <div class="detail-stat-grid">
            <div class="detail-stat"><span>{$locale.t("ui.app.132")}</span><strong>{$locale.read((typeof displayData.stats.ms==='number'?duration(displayData.stats.ms):'—'))}</strong></div>
            <div class="detail-stat"><span>{$locale.t("ui.app.131")}</span><strong>{fmt(displayData.stats.plays)} {$locale.t("ui.detail-dialog.024")}</strong><small>{$locale.t("ui.detail-dialog.025")} {fmt(displayData.stats.plays30)} {$locale.t("ui.detail-dialog.024")}</small></div>
            <div class="detail-stat"><span>{$locale.t("ui.detail-dialog.026")}</span><strong>{fmt(displayData.stats.days)} {$locale.t("ui.app.108")}</strong><small>{$locale.t("ui.detail-dialog.027")} {fmt(displayData.stats.revisits)} {$locale.t("ui.app.108")}</small></div>
            <div class="detail-stat"><span>{$locale.t("ui.detail-dialog.028")}</span><strong class="detail-date">{$locale.date(displayData.stats.lastPlayAt??"—")}</strong><small>{$locale.t("ui.detail-dialog.029")} {$locale.date(displayData.stats.firstPlayAt??"—")}</small></div>
          </div>
          <dl class="detail-facts detail-facts-compact"><div><dt>{$locale.t("ui.detail-dialog.030")}</dt><dd>{displayData.stats.sourceLabel??$locale.t("ui.detail-dialog.031")}</dd></div><div><dt>{$locale.t("ui.detail-dialog.032")}</dt><dd>{fmt(displayData.stats.events)} {$locale.t("ui.app.169")}</dd></div><div><dt>{$locale.t("ui.detail-dialog.033")}</dt><dd>{fmt(displayData.stats.zero)} {$locale.t("ui.app.169")}</dd></div><div><dt>{$locale.t("ui.detail-dialog.034")}</dt><dd>{fmt(displayData.stats.missing)} {$locale.t("ui.app.169")}</dd></div><div><dt>{$locale.t("ui.detail-dialog.035")}</dt><dd>{displayData.stats.saved==null?$locale.t("ui.detail-dialog.036"):displayData.stats.saved?$locale.t("ui.detail-dialog.037"):$locale.t("ui.detail-dialog.038")}</dd></div><div><dt>{$locale.t("ui.detail-dialog.039")}</dt><dd>{fmt(displayData.stats.playlistCount)}</dd></div><div><dt>{$locale.t("ui.detail-dialog.040")}</dt><dd>{$locale.date(displayData.stats.firstAt??"—")}</dd></div><div><dt>{$locale.t("ui.detail-dialog.041")}</dt><dd>{$locale.date(displayData.stats.lastAt??"—")}</dd></div>{#if displayData.subject?.uri}<div><dt>{$locale.t("ui.detail-dialog.042")}</dt><dd><code>{displayData.subject.uri}</code></dd></div>{/if}</dl>
          {#if !all&&displayData.lifetimeStats}<p class="detail-lifetime">{$locale.t("ui.detail-dialog.043")} {fmt(displayData.lifetimeStats.plays)} {$locale.t("ui.detail-dialog.044")} {$locale.read((typeof displayData.lifetimeStats.ms==='number'?duration(displayData.lifetimeStats.ms):$locale.t("ui.detail-dialog.034")))} {$locale.t("ui.detail-dialog.045")} {$locale.date(displayData.lifetimeStats.lastPlayAt??"—")}</p>{/if}
        {/if}
        {#if displayEvent||displayData.selectedEvent||eventLoading||eventError}
          <section class="detail-block"><h3>{$locale.t("ui.detail-dialog.046")}</h3>{#if eventLoading}<p class="subtle">{$locale.t("ui.detail-dialog.047")}</p>{:else if displayEvent?.event}<EventFacts row={displayEvent.event} columns={displayEvent.columns}/>{:else if displayData.selectedEvent}<EventFacts row={displayData.selectedEvent} columns={displayData.columns}/>{:else}<p class="subtle">{$locale.text(eventError)||$locale.t("ui.detail-dialog.048")}</p>{/if}</section>
        {/if}
        {#if chartSpec}<TechnicalChart spec={chartSpec} {dark} compact={true}/>{/if}
        {#if displayData.subject?.links&&Object.values(displayData.subject.links).some(validTarget)}
          <section class="detail-block"><h3>{$locale.t("ui.detail-dialog.049")}</h3><div class="detail-links">{#each Object.entries(displayData.subject.links) as [kind,value]}{#if validTarget(value)&&!sameTarget(validTarget(value)!)}<button class="outline-button" data-detail-focus={'link:'+kind} onclick={()=>go(validTarget(value)!)}>{categoryNames[kind+'s']??kind}{$locale.t("ui.detail-dialog.050")} <Icon name="chevron" size={15}/></button>{/if}{/each}</div></section>
        {/if}
        {#if displayData.related}
          <div class="detail-related-grid">{#each Object.entries(displayData.related) as [key,rows]}{#if rows.length}<section class="detail-block"><h3>{$locale.t("ui.detail-dialog.051")} {categoryNames[key]??key}</h3><ol class="detail-rank">{#each rows.slice(0,10) as row,i}<li><span class="rank-index">{i+1}</span><div><button disabled={!targetFor(row)} class="text-button detail-name" data-detail-focus={'related:'+key+':'+i} onclick={()=>detailRow(row)}>{$locale.read((titleText(row)))}</button><small>{String(row.artist??'')}</small></div><span>{$locale.read((typeof row.ms==='number'?duration(row.ms):'—'))}</span></li>{/each}</ol></section>{/if}{/each}</div>
        {/if}
        {#if displayData.breakdown}
          <details class="detail-block"><summary>{$locale.t("ui.detail-dialog.052")}</summary><div class="detail-breakdowns">{#each Object.entries(displayData.breakdown) as [key,rows]}{#if rows.length}<div><h4>{categoryNames[key]??key}</h4>{#each rows as row}<p><span>{$locale.read((formatCell(row.label??row.key)))}</span><strong>{fmt(row.count)} {$locale.t("ui.app.169")}</strong></p>{/each}</div>{/if}{/each}</div></details>
        {/if}
        <section class="detail-block"><div class="detail-history-head"><h3>{$locale.t("ui.detail-dialog.053")}</h3><span class="chip">{$locale.read((number(displayData.total??0)))} {$locale.t("ui.app.169")}</span></div>
          <form class="detail-history-filter" onsubmit={filter}><input aria-label={$locale.t("ui.detail-dialog.054")} placeholder={$locale.t("ui.detail-dialog.055")} bind:value={search}/><select aria-label={$locale.t("ui.detail-dialog.056")} bind:value={sort} onchange={()=>{offset=0;void load();}}><option value="newest">{$locale.t("ui.app.135")}</option><option value="oldest">{$locale.t("ui.app.136")}</option><option value="longest">{$locale.t("ui.app.137")}</option></select><button type="submit" class="outline-button compact">{$locale.t("ui.detail-dialog.057")}</button></form>
          {#if displayData.rows.length}<div class="table-scroll detail-history-table" role="region" aria-label={$locale.t("ui.detail-dialog.058")}><table><thead><tr><th>{$locale.t("ui.detail-dialog.059")}</th><th>{$locale.t("ui.app.132")}</th><th>{$locale.t("ui.detail-dialog.060")}</th><th>{$locale.t("ui.detail-dialog.061")}</th></tr></thead><tbody>{#each displayData.rows as row}<tr><td>{$locale.read((formatCell(row.at??row.ts,undefined,'at')))}</td><td>{$locale.read((formatCell(row.ms,'duration')))}</td><td>{$locale.read((formatCell(row.platform)))}</td><td>{#if typeof row.id==='number'}<button class="text-button" data-detail-focus={'play:'+row.id} onclick={()=>playRow(row)}>{$locale.t("ui.detail-dialog.062")} <Icon name="chevron" size={13}/></button>{/if}</td></tr>{/each}</tbody></table></div>
          <div class="pagination"><span>{$locale.read((number((displayData.offset??0)+1)))}–{$locale.read((number((displayData.offset??0)+displayData.rows.length)))} / {$locale.read((number(displayData.total)))} {$locale.t("ui.app.169")}</span><div><button class="outline-button compact" disabled={loading||offset===0} onclick={()=>{offset=Math.max(0,offset-limit);void load();}}>{$locale.t("ui.app.172")}</button><button class="outline-button compact" disabled={loading||offset+displayData.rows.length>=displayData.total} onclick={()=>{offset+=limit;void load();}}>{$locale.t("ui.app.174")}</button></div></div>
          {:else}<p class="subtle">{$locale.t("ui.detail-dialog.063")}</p>{/if}
        </section>
      {/if}
      {#if displayData.note}<p class="subtle detail-note">{displayData.note}</p>{/if}
    {/if}
  </div>
</dialog>
