<script lang="ts">
  import {locale,message as messageKey,setLanguage,languageOptions} from "./i18n";

  import {onDestroy,untrack} from 'svelte';
  import {query,putWrappedNote,removeWrappedNote,openWrappedEvidence} from './bridge';
  import {duration,number,formatCell,type Result} from './model';
  import {entityUri,type DetailOpen} from './detail';
  import {noteCategories,isRank,uriKind,type ReviewMetric,type ReviewRank,type PersonalNote,type YearReviewData} from './yearReview';
  import Icon from './Icon.svelte';
  import type {ArtworkMap,OnlineArtworkMap} from './artwork';
  import type {Row} from './model';
  import Empty from './Empty.svelte';
  import ReviewRanks from './ReviewRanks.svelte';
  import DataTable from './DataTable.svelte';
  interface Props {initialYear?:string;profileId:string;refreshId:number;busyImport:boolean;onRefresh:()=>void;onStudio?:(period:{from:string;to:string})=>void;onDetail?:DetailOpen;onYearChange:(year:string)=>void;onRawToggle:(open:boolean)=>void;onRawPage:(delta:number)=>void;raw:Result|null;rawLoading:boolean;rawError:string;artworks:ArtworkMap;onlineItems:OnlineArtworkMap;onlineEnabled:boolean;onlineBusy:boolean;onArtwork:(row:Row,trigger:HTMLElement)=>void;onFind:(row:Row)=>void;onRawRetry:()=>void}
  let {initialYear,profileId,refreshId,busyImport,onRefresh,onStudio,onDetail,onYearChange,onRawToggle,onRawPage,raw,rawLoading,rawError,artworks,onlineItems,onlineEnabled,onlineBusy,onArtwork,onFind,onRawRetry}:Props=$props();
  let data=$state<YearReviewData|null>(null),loading=$state(false),error=$state(''),notice=$state(''),year=$state<string>('');
  let displayData=$derived($locale.localize(data));
  let rawOpen=$state(false);
  let editor=$state(false),category=$state('top_track'),rank=$state(1),label=$state(''),uri=$state(''),note=$state(''),noteSaving=$state(false),noteError=$state('');
  let seq=0,noteSeq=0,disposed=false,initialYearUsed=false;
  let years=$derived((data?.years??[]).slice().sort((a,b)=>b-a));
  let selected=$derived(data?.selectedYear??null);
  let meaningfulOfficial=$derived(Boolean(data?.official?.stats?.some(x=>x.value!=null)||data?.official?.identity?.length||Object.values(data?.official?.ranks??{}).some(rows=>rows?.some(r=>r.name||entityUri(r.uri)))));
  let localAvailable=$derived(Boolean(data?.local?.source));
  let maxMonth=$derived(Math.max(1,...(data?.local?.months??[]).map(r=>typeof r.ms==='number'?r.ms:0)));
  let candidates=$derived(category==='top_track'?data?.local?.tracks??[]:category==='top_artist'?data?.local?.artists??[]:category==='top_album'?data?.local?.albums??[]:[]);
  $effect(()=>{const id=profileId,version=refreshId;untrack(()=>{year='';data=null;noteSeq++;noteSaving=false;notice='';resetRaw();clearEditor();const restored=!initialYearUsed&&initialYear&&/^\d{4}$/.test(initialYear)?Number(initialYear):undefined;initialYearUsed=true;void load(id,restored,version);});});
  onDestroy(()=>{disposed=true;seq++;});
  async function load(id:string,y:number|undefined,_version:number=0){
    const request=++seq;loading=true;error='';
    try{
      const result=await query(id,'year_review',y?{year:y}:{} ) as YearReviewData;
      if(disposed||request!==seq)return;
      if(!result||!Array.isArray(result.years)||!result.official||!result.local||!Array.isArray(result.personal))throw new Error('Invalid year review');
      data=result;year=result.selectedYear==null?'':String(result.selectedYear);onYearChange(year);
    }catch{if(!disposed&&request===seq)error=messageKey("ui.year-review.001");}
    finally{if(!disposed&&request===seq)loading=false;}
  }
  function selectYear(y:string){
    year=y;noteSeq++;noteSaving=false;notice='';onYearChange(y);resetRaw();clearEditor();data=null;void load(profileId,y?Number(y):undefined);
  }
  function adjacent(delta:number){
    const idx=years.indexOf(Number(year)),target=years[idx+delta];if(target!=null)selectYear(String(target));
  }
  function goSection(id:string){
    const heading=document.getElementById(id);
    if(!heading)return;
    heading.focus({preventScroll:true});
    heading.scrollIntoView({block:'start'});
  }
  function resetRaw(){rawOpen=false;onRawToggle(false);}
  function openRaw(e:Event){const target=e.currentTarget as HTMLDetailsElement;rawOpen=target.open;onRawToggle(rawOpen);}
  const openDetailInYear:DetailOpen=(target,row,trigger)=>{if(onDetail&&selected)onDetail(target,row,trigger,{from:String(selected)+'-01-01',to:String(selected)+'-12-31'});};
  function metricValue(m:ReviewMetric){return m.value==null?'—':typeof m.value==='number'&&m.unit==='ms'?duration(m.value):formatCell(m.value)+(m.unit?' '+m.unit:'');}
  function missingTotal(){return Object.values(data?.official?.ranks??{}).flat().filter(r=>!r?.name).length;}
  function clearEditor(){editor=false;category='top_track';rank=1;label='';uri='';note='';noteError='';}
  function edit(n:PersonalNote){editor=true;category=n.category;rank=n.rank;label=n.label;uri=n.uri??'';note=n.note??'';noteError='';}
  function useCandidate(index:string){const r=candidates[Number(index)];if(r){label=r.name??'';uri=entityUri(r.uri)&&r.uri.split(':')[1]===uriKind(category)?r.uri:'';}}
  async function saveNote(e:SubmitEvent){
    e.preventDefault();if(!selected||noteSaving)return;
    const value=label.trim(),link=uri.trim(),kind=uriKind(category),r=isRank(category)?Number(rank):1;
    if(!value||value.length>160||!Number.isInteger(r)||r<1||r>20){noteError=messageKey("ui.year-review.002");return;}
    if(link&&(!kind||!entityUri(link)||link.split(':')[1]!==kind)){noteError=messageKey("ui.year-review.003");return;}
    noteSaving=true;noteError='';const id=profileId,y=selected,request=++noteSeq;
    try{await putWrappedNote(id,y,category,r,value,link||undefined,note.trim()||undefined);if(!disposed&&request===noteSeq&&id===profileId&&year===String(y)){clearEditor();notice=messageKey("ui.year-review.004");void load(id,y);}}
    catch{if(!disposed&&request===noteSeq)noteError=messageKey("ui.year-review.005");}
    finally{if(!disposed&&request===noteSeq)noteSaving=false;}
  }
  async function deleteNote(n:PersonalNote){
    if(noteSaving)return;noteSaving=true;const id=profileId,y=n.year,request=++noteSeq;
    try{await removeWrappedNote(id,y,n.category,n.rank);if(!disposed&&request===noteSeq&&id===profileId&&year===String(y)){notice=messageKey("ui.year-review.006");void load(id,y);}}
    catch{if(!disposed&&request===noteSeq)noteError=messageKey("ui.year-review.007");}
    finally{if(!disposed&&request===noteSeq)noteSaving=false;}
  }
  async function evidence(kind:string){if(kind!=='club'&&kind!=='role')return;try{await openWrappedEvidence(kind);}catch{notice=messageKey("ui.year-review.008");}}
  const catName=(key:string)=>$locale.text(noteCategories.find(c=>c[0]===key)?.[1]??key);
  const monthLabel=(m:string|number)=>{const n=typeof m==='number'?m:/^\d{4}-\d\d$/.test(m)?Number(m.slice(5)):NaN;if(!Number.isInteger(n)||n<1||n>12)return String(m);return $locale.code==='ja'?n+$locale.t('ui.timeline-plot.001'):new Intl.DateTimeFormat($locale.intl,{month:'short',timeZone:'UTC'}).format(new Date(Date.UTC(2025,n-1,1)));};
</script>
<section class="review-toolbar panel" aria-label={$locale.t("ui.year-review.009")}>
  <div><span class="eyebrow">{$locale.t("ui.year-review.010")}</span><h2>{selected==null?$locale.t("ui.model.018"):String(selected)+$locale.t("ui.year-review.011")}</h2><p class="subtle">{$locale.t("ui.year-review.012")}</p></div>
  <div class="review-controls"><button class="outline-button compact" disabled={loading||years.indexOf(Number(year))===years.length-1||!year} onclick={()=>adjacent(1)}><Icon name="left" size={15}/>{$locale.t("ui.year-review.013")}</button><label class="sr-only" for="review-year">{$locale.t("ui.year-review.014")}</label><select id="review-year" value={year} onchange={e=>selectYear(e.currentTarget.value)} disabled={loading||!years.length}>{#if !years.length}<option value="">{$locale.t("ui.year-review.015")}</option>{/if}{#each years as y}<option value={String(y)}>{String(y)}{$locale.t("ui.year-review.011")}</option>{/each}</select><button class="outline-button compact" disabled={loading||years.indexOf(Number(year))<=0} onclick={()=>adjacent(-1)}>{$locale.t("ui.year-review.016")}<Icon name="chevron" size={15}/></button><button class="primary-button compact" disabled={busyImport} onclick={onRefresh}><Icon name="import" size={15}/>{$locale.t("ui.year-review.017")}</button></div>
  <p class="subtle review-import-note">{$locale.t("ui.year-review.018")}</p>
  {#if displayData&&selected!=null}<div class="review-shortcuts" role="group" aria-label={$locale.t("ui.year-review.019")}>
    <button class="outline-button compact" onclick={()=>goSection('review-official-heading')}>{$locale.t("ui.year-review.020")} <small>{displayData.official.available?$locale.t("ui.year-review.021"):$locale.t("ui.year-review.022")}</small><Icon name="chevron" size={14}/></button>
    <button class="outline-button compact" onclick={()=>goSection('review-local-heading')}>{$locale.t("ui.year-review.023")} <small>{localAvailable?$locale.t("ui.year-review.024"):$locale.t("ui.year-review.022")}</small><Icon name="chevron" size={14}/></button>
    <button class="outline-button compact" onclick={()=>goSection('review-personal-heading')}>{$locale.t("ui.year-review.025")} <small>{$locale.read((number(displayData.personal.length)))} {$locale.t("ui.app.169")}</small><Icon name="chevron" size={14}/></button>
  </div>{/if}
</section>
{#if notice}<div class="notice" role="status">{$locale.text(notice)}<button class="icon-button" aria-label={$locale.t("ui.app.085")} onclick={()=>notice=''}><Icon name="close" size={15}/></button></div>{/if}
{#if error}<div class="panel"><Empty icon="info" title={$locale.t("ui.year-review.026")} text={$locale.text(error)}><button class="outline-button" onclick={()=>load(profileId,year?Number(year):undefined)}>{$locale.t("ui.app.016")}</button></Empty></div>
{:else if loading&&!displayData}<div class="panel loading-panel" role="status"><span class="spinner"></span>{$locale.t("ui.year-review.027")}</div>
{:else if displayData&&selected!=null}
  <section class="review-hero" aria-label={$locale.t("ui.year-review.028")}>
    <div class="review-hero-head"><span class="eyebrow">{$locale.t("ui.year-review.029")}</span><span class="review-year-number">{String(selected)}</span><h2 id="review-local-heading" tabindex="-1">{$locale.t("ui.year-review.030")}</h2><p>{localAvailable?displayData.local.source==='extended'?$locale.t("ui.year-review.031"):$locale.t("ui.year-review.032"):$locale.t("ui.year-review.033")}</p></div>
    {#if localAvailable}<div class="review-hero-stats">{#each displayData.local.stats.filter(m=>m.value!=null).slice(0,6) as m}<div><span>{m.label}</span><strong>{$locale.read((metricValue(m)))}</strong></div>{/each}</div>{:else}<p>{$locale.t("ui.year-review.034")}</p>{/if}
    {#if displayData.local.coverageNote}<p class="review-coverage">{displayData.local.coverageNote}</p>{/if}
  </section>
  {#if localAvailable}
    {#if displayData.local.titles?.length}<div class="review-titles">{#each displayData.local.titles as t}<article class="panel"><span class="eyebrow">{$locale.t("ui.year-review.035")}</span><strong>{t.title}</strong><p class="subtle">{t.reason}</p></article>{/each}</div>{/if}
    <div class="review-local-grid">
      <ReviewRanks title={$locale.t("ui.year-review.036")} rows={displayData.local.tracks} onDetail={openDetailInYear} onError={m=>notice=m}/>
      <ReviewRanks title={$locale.t("ui.year-review.037")} rows={displayData.local.artists} onDetail={openDetailInYear} onError={m=>notice=m}/>
      <ReviewRanks title={$locale.t("ui.year-review.038")} rows={displayData.local.albums} onDetail={openDetailInYear} onError={m=>notice=m}/>
    </div>
    {#if onStudio&&selected}<button class="outline-button compact" onclick={()=>onStudio?.({from:String(selected)+"-01-01",to:String(selected)+"-12-31"})}><Icon name="studio" size={16}/>{$locale.t("ui.next.studio.entry")}</button>{/if}{#if displayData.local.months.length}<section class="panel review-months"><div class="review-section-heading"><h2>{$locale.t("ui.year-review.039")}</h2><span class="subtle">{$locale.t("ui.year-review.040")}</span></div><div class="review-month-chart" aria-label={$locale.t("ui.detail-dialog.001")}>{#each displayData.local.months as m}<div><span title={$locale.read((typeof m.ms==='number'?duration(m.ms)+' / '+number(m.plays)+$locale.t("ui.year-review.041"):$locale.t("ui.technical-chart.013")))} class="review-month-track"><i style:height={typeof m.ms==='number'?Math.max(m.ms===0?0:2,m.ms/maxMonth*100)+'%':'0%'}></i></span><small>{$locale.read((monthLabel(m.month)))}</small><strong>{$locale.read((typeof m.ms==='number'?duration(m.ms):'—'))}</strong></div>{/each}</div><details class="tech-values"><summary>{$locale.t("ui.year-review.042")}</summary><div class="table-scroll"><table><thead><tr><th>{$locale.t("ui.timeline-plot.001")}</th><th>{$locale.t("ui.app.132")}</th><th>{$locale.t("ui.app.131")}</th></tr></thead><tbody>{#each displayData.local.months as m}<tr><td>{$locale.read((monthLabel(m.month)))}</td><td>{$locale.read((typeof m.ms==='number'?number(m.ms)+' ms':'—'))}</td><td>{$locale.read((number(m.plays)))} {$locale.t("ui.detail-dialog.024")}</td></tr>{/each}</tbody></table></div></details></section>{/if}
    {#if displayData.local.previous}<section class="panel review-comparison"><div class="review-section-heading"><h2>{$locale.t("ui.year-review.043")}</h2><span class="subtle">{String(displayData.local.previous.year)}{$locale.t("ui.year-review.044")} {String(selected)}{$locale.t("ui.year-review.045")}</span></div><div class="review-compare-grid">{#each displayData.local.stats as m}{@const p=displayData.local.previous.stats.find(x=>x.key===m.key)}{#if p&&m.value!=null&&p.value!=null}<div><span>{m.label}</span><p>{$locale.read((metricValue(p)))} <Icon name="chevron" size={14}/> <strong>{$locale.read((metricValue(m)))}</strong></p></div>{/if}{/each}</div><p class="subtle">{$locale.t("ui.year-review.046")}</p></section>{/if}
  {/if}
  <section class="review-official panel" aria-label={$locale.t("ui.year-review.047")}>
    <div class="review-section-heading"><div><span class="eyebrow">{$locale.t("ui.year-review.048")}</span><h2 id="review-official-heading" tabindex="-1">{$locale.t("ui.year-review.049")}</h2><p class="subtle">{displayData.official.available?$locale.t("ui.year-review.050"):$locale.t("ui.year-review.051")}</p></div><span class="chip">{displayData.official.available?$locale.t("ui.year-review.052"):$locale.t("ui.year-review.022")}</span></div>
    {#if displayData.official.stats?.some(m=>m.value!=null)}<div class="review-official-stats">{#each displayData.official.stats.filter(m=>m.value!=null) as m}<div><span>{m.label}</span><strong>{$locale.read((metricValue(m)))}</strong></div>{/each}</div>{/if}
    {#if displayData.official.identity?.length}<div class="review-identities">{#each displayData.official.identity.filter(x=>x.value) as item}<article><span>{item.label} · {item.source==='personal'?$locale.t("ui.year-review.025"):$locale.t("ui.year-review.053")}</span><strong>{item.value}</strong>{#if 'rawCode' in item||'nameEvidence' in item}<details><summary>{$locale.t("ui.year-review.054")}</summary><p class="subtle">{String((item as any).rawCode??'')} · {String((item as any).nameEvidence??'')}</p>{#if (item.category==='club'||item.category==='role')&&(item as any).evidenceUrl}<button class="text-button compact" onclick={()=>evidence(item.category)}>{$locale.t("ui.year-review.055")} <Icon name="external" size={12}/></button>{/if}</details>{/if}</article>{/each}</div>{/if}
    {#if displayData.official.available}
      {#if (displayData.official as any).extendedFieldsPresent===false}<p class="review-missing"><Icon name="info" size={16}/><span>{$locale.t("ui.year-review.056")}</span></p>{/if}
      <div class="review-local-grid">{#each [['tracks',$locale.t("ui.year-review.057")],['artists',$locale.t("ui.year-review.058")],['albums',$locale.t("ui.year-review.059")],['genres',$locale.t("ui.year-review.060")]] as item}{@const ranks=displayData.official.ranks[item[0] as keyof typeof displayData.official.ranks]??[]}{#if ranks.some(r=>r.name||entityUri(r.uri))}<ReviewRanks title={item[1]} rows={ranks} official onDetail={openDetailInYear} onError={m=>notice=m}/>{/if}{/each}</div>
      {#if displayData.official.monthlyArtists?.some(r=>r.name)}<details class="review-monthly-artists"><summary>{$locale.t("ui.year-review.061")}</summary><div>{#each displayData.official.monthlyArtists.filter(r=>r.name) as r}<p><span>{String(r.month??'')}</span><strong>{r.name}</strong></p>{/each}</div></details>{/if}
      {#if displayData.official.ranks.genres?.some(r=>!r.name&&r.identifier)}<details class="review-concepts"><summary>{$locale.t("ui.year-review.062")}</summary>{#each displayData.official.ranks.genres.filter(r=>!r.name&&r.identifier) as r}<div><strong>{String(r.rank)}{$locale.t("ui.review-ranks.002")}</strong><code>{String(r.identifier)}</code>{#if r.nameCandidate}<p class="subtle">{$locale.t("ui.year-review.063")}{String(r.nameCandidate)}{$locale.t("ui.year-review.064")}{r.candidateEvidence?' · '+String(r.candidateEvidence):''}</p>{/if}<button class="text-button compact" onclick={()=>{editor=true;category='top_genre';rank=Number(r.rank??1);label='';uri='';note='';}}>{$locale.t("ui.year-review.065")}</button></div>{/each}</details>{/if}
      {#if missingTotal()}<p class="review-missing"><Icon name="info" size={17}/><span>{$locale.t("ui.year-review.066")} {missingTotal()} {$locale.t("ui.year-review.067")}</span></p>{/if}
      {#if !meaningfulOfficial}<p class="subtle">{$locale.t("ui.year-review.068")}</p>{/if}
    {/if}
  </section>
  <section class="panel review-personal" aria-label={$locale.t("ui.year-review.025")}>
    <div class="review-section-heading"><div><h2 id="review-personal-heading" tabindex="-1">{$locale.t("ui.year-review.025")}</h2><p class="subtle">{$locale.t("ui.year-review.069")}</p></div><button class="outline-button compact" onclick={()=>editor=!editor}><Icon name="plus" size={15}/>{editor?$locale.t("ui.year-review.070"):$locale.t("ui.year-review.071")}</button></div>
    {#if displayData.personal.length}<div class="personal-note-list">{#each displayData.personal as n}<article><div><small>{$locale.read((catName(n.category)))}{isRank(n.category)?' '+n.rank+$locale.t("ui.review-ranks.002"):''} {$locale.t("ui.year-review.072")}</small><strong>{n.label}</strong>{#if n.note}<p class="subtle">{n.note}</p>{/if}</div><button class="text-button compact" disabled={noteSaving} onclick={()=>edit(n)}>{$locale.t("ui.year-review.073")}</button><button class="outline-button compact" disabled={noteSaving} onclick={()=>deleteNote(n)}>{$locale.t("ui.year-review.074")}</button></article>{/each}</div>{:else}<p class="subtle">{$locale.t("ui.year-review.075")}</p>{/if}
    {#if editor}<form class="personal-note-form" onsubmit={saveNote}>
      <label>{$locale.t("ui.stats.003")}<select bind:value={category} onchange={()=>{rank=1;uri='';}}>{#each noteCategories as c}<option value={c[0]}>{$locale.text(c[1])}</option>{/each}</select></label>
      {#if isRank(category)}<label>{$locale.t("ui.year-review.076")}<input type="number" min="1" max="20" bind:value={rank} required/></label>{/if}
      {#if candidates.length}<label>{$locale.t("ui.year-review.077")}<select onchange={e=>useCandidate(e.currentTarget.value)}><option value="">{$locale.t("ui.year-review.078")}</option>{#each candidates as c,i}<option value={String(i)}>{c.name??$locale.t("ui.year-review.079")}{c.artist?' · '+c.artist:''}</option>{/each}</select></label>{/if}
      <label>{$locale.t("ui.year-review.080")}<input required maxlength="160" bind:value={label} placeholder={$locale.t("ui.year-review.081")}/></label>
      {#if uriKind(category)}<label>{$locale.t("ui.year-review.082")}<input maxlength="100" bind:value={uri} placeholder={'spotify:'+uriKind(category)+':…'}/></label>{/if}
      <label>{$locale.t("ui.year-review.083")}<textarea maxlength="500" bind:value={note} rows="2"></textarea></label>
      <div><button class="primary-button" type="submit" disabled={noteSaving}>{$locale.t("ui.year-review.084")}</button><button class="outline-button" type="button" onclick={clearEditor}>{$locale.t("ui.app.081")}</button></div>
    </form>{/if}
    {#if noteError}<p class="error-text" role="alert">{$locale.text(noteError)}</p>{/if}
  </section>
  <details class="panel review-raw results-section" ontoggle={openRaw}><summary>{$locale.t("ui.year-review.085")}</summary><p class="subtle">{$locale.t("ui.year-review.086")}</p>
    {#if rawLoading}<p class="subtle">{$locale.t("ui.year-review.087")}</p>{:else if rawError}<p class="error-text">{$locale.text(rawError)}</p><button class="outline-button" onclick={onRawRetry}>{$locale.t("ui.app.016")}</button>{:else if raw?.rows.length}<DataTable rows={raw.rows} columns={raw.columns} tracks={true} showArtwork={true} {artworks} {onlineItems} {onlineEnabled} {onlineBusy} {onArtwork} {onFind} onDetail={openDetailInYear} onError={m=>notice=m}/><div class="pagination"><span>{$locale.read((number(raw.offset+1)))}–{$locale.read((number(raw.offset+raw.rows.length)))} / {$locale.read((number(raw.total)))} {$locale.t("ui.app.169")}</span><div><button class="outline-button compact" disabled={rawLoading||raw.offset===0} onclick={()=>onRawPage(-1)}>{$locale.t("ui.app.172")}</button><button class="outline-button compact" disabled={rawLoading||raw.offset+raw.rows.length>=raw.total} onclick={()=>onRawPage(1)}>{$locale.t("ui.app.174")}</button></div></div>{:else if raw}<p class="subtle">{$locale.t("ui.year-review.088")}</p>{/if}
  </details>
{:else if displayData}<div class="panel"><Empty icon="wrapped" title={$locale.t("ui.year-review.089")} text={$locale.t("ui.year-review.090")}/></div>{/if}
