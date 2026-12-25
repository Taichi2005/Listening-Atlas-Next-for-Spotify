<script lang="ts">
  import {locale,message as messageKey,setLanguage,languageOptions} from "./i18n";

  import {onDestroy,untrack,tick} from 'svelte';
  import {query} from './bridge';
  import Icon from './Icon.svelte';
  import Stats from './Stats.svelte';
  import Empty from './Empty.svelte';
  import TimelineRail from './TimelineRail.svelte';
  import TimelinePlot from './TimelinePlot.svelte';import DayExplorer from './DayExplorer.svelte';
  import {number,duration,titleText,type Row} from './model';
  import {targetFor,type DetailOpen} from './detail';
  import {type Bucket,type DayRange,type Grain,type TimelineResult,type TimelineBookmark,type TimelineSelection,validRange,clampRange,equalRange,dayEpoch,epochDay,daysIn,DAY,grainLabel,rangeText,bucketLabel,preciseDuration} from './timeline';
  interface Props {profileId:string;from:string;to:string;media:string;dark:boolean;refreshId:number;onDetail?:DetailOpen;onDiscovery?:()=>void;onStudio?:(period:{from:string;to:string})=>void;initialBookmark?:TimelineBookmark|null;onBookmark?:(bookmark:TimelineBookmark|null)=>void}
  let {profileId,from,to,media,dark,refreshId,onDetail,onDiscovery,onStudio,initialBookmark,onBookmark}:Props=$props();
  type Selection=TimelineSelection; let initialUsed=false;
  interface Scope {id:string;opts:Record<string,unknown>}
  let activeScope=$state<Scope>({id:'',opts:{}});
  let data=$state<TimelineResult|null>(null);
  let displayData=$derived($locale.localize(data));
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
  let selectedDay=$state<string|null>(null);
  let dayOrigin:{scroll:number;trigger:HTMLElement|null;key:string}|null=null;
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
    seq++;cancelled();selectedDay=null;dayOrigin=null;activeScope=scope;data=null;selection=null;confirmed=null;trail=[];error='';rangeError='';draftFrom='';draftTo='';draftGrain='month';drillKey='';
        if(scope.id){
      const bookmark=!initialUsed?initialBookmark:null;initialUsed=true;
      if(bookmark){trail=bookmark.trail.slice(-20).map(copy);void load(scope,copy(bookmark.selection));}
      else{onBookmark?.(null);void load(scope,null);}
    }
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
      onBookmark?.(confirmed?{selection:copy(confirmed),trail:trail.map(copy)}:null);
      drillKey=next.rows[0]?.key??'';
      rangeError='';
    }catch{
      if(!disposed&&request===seq)error=messageKey("ui.timeline-explorer.001");
    }finally{if(!disposed&&request===seq)loading=false;}
  }
  function commit(range:DayRange,grain:Grain,month?:string,remember=true){
    cancelled();
    if(!data?.domain)return;
    const clamped=clampRange(range,data.domain);
    if(!clamped){rangeError=messageKey("ui.timeline-explorer.002");return;}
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
  async function openDay(row:Bucket,trigger?:HTMLElement){
    if(!data?.range||data.grain!=='day'||row.from!==row.to||row.key!==row.from||!validRange({from:row.key,to:row.key})||row.key<data.range.from||row.key>data.range.to||loading||preview)return;
    const active=document.getElementById('tl-drill');
    dayOrigin={scroll:window.scrollY,trigger:trigger??active,key:row.key};
    drillKey=row.key;cancelled();selectedDay=row.key;
    await tick();
    if(selectedDay===row.key)document.querySelector('.day-explorer')?.scrollIntoView({block:'start',behavior:'instant'});
  }
  async function closeDay(){
    const origin=dayOrigin,key=selectedDay;selectedDay=null;dayOrigin=null;
    await tick();await new Promise<void>(resolve=>requestAnimationFrame(()=>resolve()));
    if(!origin||!key||selectedDay)return;
    const direct=origin.trigger?.isConnected&&origin.trigger.getClientRects().length?origin.trigger:undefined;
    const fallback=[...document.querySelectorAll<HTMLElement>('[data-day-drill]')].find(el=>el.dataset.dayDrill===origin.key);
    (direct??fallback??document.getElementById('tl-drill'))?.focus({preventScroll:true});
    window.scrollTo({top:origin.scroll,left:0,behavior:'instant'});
  }
  function drill(row:Bucket,trigger?:HTMLElement){
    if(loading||preview)return;
    if(data?.grain==='day'){void openDay(row,trigger);return;}
    commit({from:row.from,to:row.to},'day',data?.grain==='month'?row.key:undefined);
  }
  function drillSelected(e:MouseEvent){
    const row=data?.rows.find(r=>r.key===drillKey);
    if(row)drill(row,e.currentTarget instanceof HTMLElement?e.currentTarget:undefined);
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
    else rangeError=messageKey("ui.timeline-explorer.003");
  }
  function submitRange(event:SubmitEvent){
    event.preventDefault();cancelled();
    const range={from:draftFrom,to:draftTo};
    if(!validRange(range)){rangeError=messageKey("ui.timeline-explorer.004");return;}
    const domain=data?.domain;
    if(!domain||range.from<domain.from||range.to>domain.to){rangeError=messageKey("ui.timeline-explorer.005");return;}
    if(draftGrain==='day'&&daysIn(range)>62||draftGrain==='week'&&daysIn(range)>126){rangeError=messageKey("ui.timeline-explorer.006");return;}
    commit(range,draftGrain);
  }
  function retry(){if(selection)void load(activeScope,copy(selection));else void load(activeScope,null);}
  let dayCount=$derived(validRange({from:draftFrom,to:draftTo})?daysIn({from:draftFrom,to:draftTo}):0);
</script>
{#if !displayData && loading}
  <div class="panel loading-panel" role="status"><span class="spinner"></span>{$locale.t("ui.timeline-explorer.007")}</div>
{:else if !displayData && error}
  <div class="panel"><Empty icon="info" title={$locale.t("ui.timeline-explorer.008")} text={$locale.text(error)}><button class="outline-button" onclick={retry}>{$locale.t("ui.app.016")}</button></Empty></div>
{:else if displayData && (!displayData.domain||!displayData.range)}
  <div class="panel"><Empty icon="folder" title={$locale.t("ui.app.160")} text={$locale.t("ui.timeline-explorer.009")}/></div>
{:else if displayData?.domain && displayData.range}
  {#if selectedDay}
    {#key selectedDay}<DayExplorer {profileId} day={selectedDay} range={displayData.range} filters={activeScope.opts} {media} {onDetail} onBack={closeDay}/>{/key}
  {/if}
  <div class="timeline-explorer-content" hidden={selectedDay!==null}>
  <section class="timeline-summary" aria-label={$locale.t("ui.timeline-explorer.010")}>
    <div class="timeline-summary-head"><span class="eyebrow">{$locale.t("ui.timeline-explorer.011")}</span><strong>{$locale.read((rangeText(displayData.range)))}（JST）</strong><span class="chip">{$locale.read((grainLabel(displayData.grain)))} · {$locale.read((number(daysIn(displayData.range))))}{$locale.t("ui.app.108")}</span></div>
    <Stats items={displayData.summary}/>
    {#if displayData.topTrack||displayData.topArtist}<div class="overview-leaders">{#each [displayData.topTrack,displayData.topArtist] as leader,i}{#if leader}<article class="panel leader-card"><span class="leader-glyph"><Icon name={i===0?'music':'rank'} size={26}/></span><div><small>{i===0?$locale.t("ui.timeline-explorer.012"):$locale.t("ui.timeline-explorer.013")}</small><h3>{$locale.read((titleText(leader)))}</h3><p>{String(leader.artist??'')} {$locale.read((typeof leader.ms==='number'?' · '+duration(leader.ms):''))}</p></div>{#if onDetail&&targetFor(leader)}<button class="outline-button compact" onclick={e=>onDetail?.(targetFor(leader)!,leader,e.currentTarget,displayData?.range??undefined)}>{$locale.t("ui.timeline-explorer.014")} <Icon name="chevron" size={14}/></button>{/if}</article>{/if}{/each}</div>{/if}
    {#if displayData.coverageSources?.length}<details class="panel coverage-sources"><summary>{$locale.t("ui.timeline-explorer.015")}</summary>{#each displayData.coverageSources as s}<p><strong>{s.source==='extended'?$locale.t("ui.import-result-summary.008"):$locale.t("ui.timeline-explorer.016")}</strong><span>{$locale.date(s.firstAt??"—")} ～ {$locale.date(s.lastAt??"—")} {$locale.t("ui.timeline-explorer.017")} {$locale.read((number(s.events)))} {$locale.t("ui.timeline-explorer.018")} {$locale.read((number(s.selectedEvents)))} {$locale.t("ui.app.169")}</span></p>{/each}<small>{$locale.t("ui.timeline-explorer.019")}</small></details>{/if}
    {#if onStudio&&displayData.range}<button class="outline-button compact" onclick={()=>onStudio?.(displayData.range!)}><Icon name="studio" size={16}/>{$locale.t("ui.next.studio.entry")}</button>{/if}{#if onDiscovery}<button class="text-button compact overview-discovery" onclick={onDiscovery}><Icon name="discover" size={16}/>{$locale.t("ui.timeline-explorer.020")} <Icon name="chevron" size={14}/></button>{/if}
  </section>
  <section class="panel timeline-panel" aria-label={$locale.t("ui.timeline-explorer.021")}>
    <div class="timeline-title"><div><span class="eyebrow">{$locale.t("ui.timeline-explorer.022")}</span><h2>{$locale.read((grainLabel(displayData.grain)))}{$locale.t("ui.timeline-explorer.023")}</h2><p class="subtle">{$locale.read((rangeText(displayData.range)))}（JST） · {displayData.grain==='day'?$locale.t("ui.timeline-explorer.024"):displayData.grain==='week'?$locale.t("ui.timeline-explorer.025"):$locale.t("ui.timeline-explorer.026")}</p></div>
      <div class="timeline-tools"><button class="outline-button compact" disabled={!trail.length||loading} onclick={previousRange}><Icon name="left" size={15}/>{$locale.t("ui.timeline-explorer.027")}</button><button class="outline-button compact" disabled={equalRange(displayData.range,displayData.domain)&&selection?.grain===(activeScope.opts.from||activeScope.opts.to?'auto':'month')} onclick={resetRange}><Icon name="refresh" size={15}/>{$locale.t("ui.timeline-explorer.028")}</button></div>
    </div>
    {#if error}<div class="notice" role="alert"><Icon name="info" size={16}/><span>{$locale.text(error)}</span><button class="outline-button compact" onclick={retry}>{$locale.t("ui.app.016")}</button></div>{/if}
    {#if loading||preview}<div class="timeline-loading" role="status"><span class="spinner"></span><span>{$locale.read((preview?$locale.t("ui.timeline-explorer.029")+rangeText(preview):$locale.t("ui.timeline-explorer.030")))} {$locale.t("ui.timeline-explorer.031")}</span></div>{/if}
    <TimelinePlot rows={displayData.rows} grain={displayData.grain} {dark} onDrill={drill}/>{#if displayData.grain==="day"}<p class="subtle day-drill-hint"><Icon name="info" size={15}/> {$locale.t("ui.day.hint")}</p>{/if}
    <div class="timeline-rule"><Icon name="info" size={15}/><span>{$locale.t("ui.timeline-explorer.032")}</span></div>
    <TimelineRail rail={displayData.rail} domain={displayData.domain} range={displayData.range} {dark} onRange={zoom}/>
    <form class="timeline-range-form" onsubmit={submitRange}>
      <div class="filter-group"><label for="tl-start">{$locale.t("ui.timeline-explorer.033")}</label><input id="tl-start" type="date" min={displayData.domain.from} max={displayData.domain.to} bind:value={draftFrom}/></div>
      <div class="filter-group"><label for="tl-end">{$locale.t("ui.timeline-explorer.034")}</label><input id="tl-end" type="date" min={displayData.domain.from} max={displayData.domain.to} bind:value={draftTo}/></div>
      <div class="filter-group"><label for="tl-grain">{$locale.t("ui.timeline-explorer.035")}</label><select id="tl-grain" bind:value={draftGrain}><option value="auto">{$locale.t("ui.timeline-explorer.036")}</option><option value="month">{$locale.t("ui.app.145")}</option><option value="week" disabled={!dayCount||dayCount>126}>{$locale.t("ui.app.144")}</option><option value="day" disabled={!dayCount||dayCount>62}>{$locale.t("ui.app.143")}</option></select></div>
      <button type="submit" class="primary-button compact">{$locale.t("ui.timeline-explorer.037")}</button>
    </form>
    <div class="timeline-quick">
      <button class="text-button compact" onclick={()=>newestDays(30)}>{$locale.t("ui.timeline-explorer.038")}</button><span class="subtle">{$locale.t("ui.timeline-explorer.039")}</span>
      {#if displayData.rows.length}
        <div class="filter-group timeline-drill"><label for="tl-drill">{displayData.grain==='day'?$locale.t("ui.day.select"):displayData.grain==='month'?$locale.t("ui.timeline-explorer.040"):$locale.t("ui.timeline-explorer.041")}</label><select id="tl-drill" bind:value={drillKey}>{#each displayData.rows as row}<option value={row.key}>{$locale.date(row.key)}</option>{/each}</select><button class="outline-button compact" disabled={!drillKey||loading||Boolean(preview)} onclick={drillSelected}>{$locale.t(displayData.grain==="day"?"ui.day.open":"ui.timeline-explorer.042")}</button></div>
      {/if}
    </div>
    {#if rangeError}<p class="error-text" role="alert">{$locale.text(rangeError)}</p>{/if}
    {#if displayData.coverage}<p class="subtle timeline-coverage">{$locale.t("ui.timeline-explorer.043")}{$locale.read((rangeText(displayData.coverage)))}{$locale.t("ui.timeline-explorer.044")}</p>{/if}
  </section>
  {#if displayData.note}<div class="data-note"><Icon name="info" size={17}/><p>{displayData.note}</p></div>{/if}
  <section class="panel results-section" aria-label={$locale.t("ui.timeline-explorer.045")}>
    <div class="results-head"><div><span class="eyebrow">{$locale.t("ui.app.164")}</span><h2>{$locale.read((grainLabel(displayData.grain)))}{$locale.t("ui.timeline-explorer.046")}</h2><span class="subtle">{$locale.read((rangeText(displayData.range)))}（JST）</span></div><span class="count-pill">{$locale.read((number(displayData.rows.length)))} {$locale.t("ui.app.102")}</span></div>
    {#if displayData.rows.length}
      <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      <div class="table-scroll timeline-table" tabindex="0" role="region" aria-label={$locale.t("ui.timeline-explorer.047")}>
        <table><thead><tr><th scope="col">{$locale.t("ui.app.102")}</th><th scope="col">{$locale.t("ui.timeline-explorer.048")}</th><th scope="col" class="num">{$locale.t("ui.app.132")}</th><th scope="col" class="num">{$locale.t("ui.app.131")}</th><th scope="col" class="num">{$locale.t("ui.import-result-summary.001")}</th><th scope="col" class="num">0ms</th><th scope="col" class="num">{$locale.t("ui.detail-dialog.034")}</th><th scope="col">{$locale.t("ui.timeline-explorer.049")}</th><th scope="col">{$locale.t("ui.timeline-explorer.050")}</th></tr></thead>
          <tbody>{#each displayData.rows as row}<tr>
            <td class="primary-cell">{$locale.date(row.key)}</td><td>{$locale.date(row.from)} ～ {$locale.date(row.to)}</td>
            <td class="num">{$locale.read((preciseDuration(row.ms)))}{#if row.ms!==null}<small class="exact-ms">{$locale.read((number(row.ms)))} ms</small>{/if}</td>
            <td class="num">{$locale.read((number(row.plays)))}</td><td class="num">{$locale.read((number(row.events)))}</td><td class="num">{$locale.read((number(row.zero)))}</td><td class="num">{$locale.read((number(row.missing)))}</td><td>{$locale.read((bucketLabel(row)))}</td>
            <td><button class="text-button" data-day-drill={displayData.grain==="day"?row.key:undefined} aria-label={displayData.grain==="day"?$locale.date(row.key)+" · "+$locale.t("ui.day.open"):$locale.date(row.key)+$locale.t("ui.timeline-explorer.051")} disabled={loading||Boolean(preview)} onclick={e=>drill(row,e.currentTarget)}>{$locale.t(displayData.grain==="day"?"ui.day.open":"ui.timeline-explorer.042")} <Icon name="chevron" size={13}/></button></td>
          </tr>{/each}</tbody></table>
      </div>
    {:else}<div class="empty"><p>{$locale.t("ui.timeline-explorer.052")}</p></div>{/if}
  </section>
  </div>
{/if}
