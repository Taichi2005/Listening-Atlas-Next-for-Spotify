<script lang="ts">
 import {onDestroy,untrack} from 'svelte';
 import {locale,type Locale} from '../i18n';
 import {query,saveStudioImage} from '../bridge';
 import {studioText,studioLanguageNames,studioLocales,type StudioKey} from './strings';
 import {dimensions,periods,kinds,metrics,groups,ratios,mediaLabels,resolvePeriod,parseSummary,parseRanks,makeCard,formatPeriod,
  type DateRange,type Preset,type CardKind,type CardMetric,type CardGroup,type CardRatio,type CardTheme,type StudioSummary,type StudioData,type CardModel} from './model';
 import {paintStudio} from './paint';
 interface Props{profileId:string;from:string;to:string;media:string;dark:boolean;refreshId:number;onError?:(message:string)=>void}
 let {profileId,from,to,media,dark,refreshId}:Props=$props();
 let preset=$state<Preset>('current'),year=$state(''),month=$state(''),customFrom=$state(''),customTo=$state('');
 let kind=$state<CardKind>('receipt'),metric=$state<CardMetric>('time'),group=$state<CardGroup>('track'),ratio=$state<CardRatio>('square');
 let cardTheme=$state<CardTheme|null>(null),cardLanguage=$state<Locale|'follow'>('follow'),top=$state(5);
 let showNames=$state(true),showDates=$state(false);
 let retryId=$state(0),anchor=$state<{key:string;summary:StudioSummary}|null>(null);
 let loaded=$state<{key:string;data:StudioData}|null>(null);
 let anchorError=$state(''),loadError=$state(''),renderError=$state(false),saving=$state(false),notice=$state<StudioKey|null>(null);
 let preview=$state.raw<{card:CardModel;url:string}|null>(null),imageLoaded=$state('');
 let disposed=false,anchorSeq=0,dataSeq=0,identity='',privacyIdentity='';
 let rootKey=$derived(JSON.stringify([profileId,media,refreshId]));
 let coverage=$derived(anchor?.key===rootKey?anchor.summary.coverage:null);
 let range=$derived(resolvePeriod(preset,{from,to},coverage,year,month,{from:customFrom,to:customTo}));
 let queryKey=$derived(anchor?.key===rootKey&&range?JSON.stringify([rootKey,range.from,range.to,metric,group,top,retryId]):'');
 let data=$derived(loaded?.key===queryKey?loaded.data:null);
 let outputLanguage=$derived(cardLanguage==='follow'?$locale.code:cardLanguage);
 let theme=$derived(cardTheme??(dark?'dark':'light'));
 let card=$derived(data&&range?makeCard(data,{kind,ratio,theme,language:outputLanguage,metric,group,media,top,showNames,showDates},range):null);
 let ready=$derived(Boolean(card&&preview?.card===card&&imageLoaded===preview.url&&!card.empty&&data?.stats.events!=null&&data.stats.events>0&&!renderError));
 const tr=(key:StudioKey,params:Record<string,string|number>={})=>studioText($locale.code,key,params);
 const desc=(item:CardKind)=>({receipt:'receiptDesc',fan:'fanDesc',wall:'wallDesc'} as const)[item];
 $effect(()=>{
   const id=profileId,key=rootKey,kindMedia=media;retryId;
   untrack(()=>{
     anchor=null;loaded=null;anchorError='';loadError='';notice=null;dataSeq++;
     if(identity!==key){
       identity=key;
       if(privacyIdentity!==id){privacyIdentity=id;showNames=true;showDates=false;}
       customFrom='';customTo='';year='';month='';preset='current';
     }
     const request=++anchorSeq;
     if(id)void loadAnchor(id,kindMedia,key,request);
   });
 });
 async function loadAnchor(id:string,medium:string,key:string,request:number){
  try{
    const summary=parseSummary(await query(id,'habits',{summaryOnly:true,...(medium?{media:medium}:{})}));
    if(disposed||request!==anchorSeq||key!==rootKey)return;
    if(!year)year=summary.coverage?.to.slice(0,4)??'';
    if(!month)month=summary.coverage?.to.slice(0,7)??'';
    if(!customFrom)customFrom=from||summary.coverage?.from||'';
    if(!customTo)customTo=to||summary.coverage?.to||'';
    anchor={key,summary};
  }catch{if(!disposed&&request===anchorSeq)anchorError=key;}
 }
 $effect(()=>{
   const key=queryKey,id=profileId,selected=range,selectedMetric=metric,selectedGroup=group,limit=top,medium=media;
   const base=anchor?.key===rootKey?anchor.summary:null;
   untrack(()=>{
     loaded=null;loadError='';notice=null;
     const request=++dataSeq;if(!key||!id||!selected||!base)return;
     void loadSelection(id,key,selected,selectedMetric,selectedGroup,limit,medium,base,request);
   });
 });
 async function loadSelection(id:string,key:string,selected:DateRange,m:CardMetric,g:CardGroup,limit:number,medium:string,base:StudioSummary,request:number){
   const opts={...(selected.from?{from:selected.from}:{}),...(selected.to?{to:selected.to}:{}),...(medium?{media:medium}:{})};
   try{
     const [summary,ranks]=await Promise.all([
       !selected.from&&!selected.to?Promise.resolve(base):query(id,'habits',{...opts,summaryOnly:true}).then(parseSummary),
       query(id,'rankings',{...opts,metric:m,group:g,limit,offset:0}).then(raw=>parseRanks(raw,m,g,limit))
     ]);
     if(disposed||request!==dataSeq||key!==queryKey)return;
     loaded={key,data:{...summary,rows:ranks}};
   }catch{if(!disposed&&request===dataSeq)loadError=key;}
 }
 $effect(()=>{
   const current=card;
   untrack(()=>{
     renderError=false;
     if(!current||current.empty){preview=null;imageLoaded='';return;}
     try{
       const target=document.createElement('canvas');paintStudio(target,current);
       const url=target.toDataURL('image/png');
       if(!url.startsWith('data:image/png;base64,'))throw new Error('PNG');
       if(preview?.url!==url)imageLoaded='';
       preview={card:current,url};
     }catch{preview=null;imageLoaded='';renderError=true;}
   });
 });
 $effect(()=>{
   // A different rendering choice clears the success/cancel notice.
   kind;ratio;theme;outputLanguage;showNames;showDates;
   untrack(()=>{notice=null;});
 });
 onDestroy(()=>{disposed=true;anchorSeq++;dataSeq++;});
 function retry(){retryId++;}
 function markPreviewLoaded(e:Event){
   const image=e.currentTarget as HTMLImageElement|null;
   if(preview&&image&&image.getAttribute('src')===preview.url&&image.naturalWidth===dimensions[ratio][0]&&image.naturalHeight===dimensions[ratio][1])imageLoaded=preview.url;
 }
 async function save(){
  const snapshot=card,target=preview,key=rootKey;
  if(!ready||!snapshot||!target||target.card!==snapshot||saving)return;
  saving=true;notice=null;
  try{
   // Freeze exactly the currently previewed model at the explicit save click.
   const png=target.url;
   const result=await saveStudioImage(png,snapshot.language);
   if(!disposed&&key===rootKey)notice=result?.saved===true?'saved':'cancelled';
  }catch{if(!disposed&&key===rootKey)notice='saveError';}
  finally{if(!disposed)saving=false;}
 }
</script>

<section class="studio-root" aria-label={tr('title')}>
 <header class="studio-hero">
   <div class="hero-sign" aria-hidden="true"><i></i><i></i><i></i><i></i></div>
   <div><span class="hero-eyebrow">LISTENING ATLAS / STUDIO</span><h2>{tr('title')}</h2><p>{tr('intro')}</p></div>
   <span class="hero-chip">PNG · LOCAL</span>
   {#if profileId}<a class="studio-jump" href="#studio-preview-panel">{tr('preview')} ↓</a>{/if}
 </header>
 {#if !profileId}
  <div class="panel studio-panel"><p>{tr('selectProfile')}</p></div>
 {:else}
 <div class="studio-layout">
  <div class="studio-editor">
   <section class="panel studio-panel">
    <h3>{tr('step1')}</h3>
    <label class="control" for="studio-period"><span>{tr('period')}</span><select id="studio-period" bind:value={preset}>
     {#each periods as p}<option value={p}>{tr(p)}</option>{/each}
    </select></label>
    {#if preset==='year'}<label class="control" for="studio-year"><span>{tr('year')}</span><input id="studio-year" type="text" inputmode="numeric" maxlength="4" placeholder="YYYY" bind:value={year}/></label>
    {:else if preset==='month'}<label class="control" for="studio-month"><span>{tr('month')}</span><input id="studio-month" type="month" bind:value={month}/></label>
    {:else if preset==='custom'}<div class="control-grid dates"><label class="control" for="studio-from"><span>{tr('from')}</span><input id="studio-from" type="date" bind:value={customFrom}/></label><label class="control" for="studio-to"><span>{tr('to')}</span><input id="studio-to" type="date" bind:value={customTo}/></label></div>{/if}
    <div class="scope-info"><span>{tr('media')}</span><strong>{tr(mediaLabels[media]??'unknownMedia')}</strong><span>{tr('available')}</span><strong>{formatPeriod(coverage,$locale.code)}</strong>{#if range}<span>{tr('requested')}</span><strong>{formatPeriod(range,$locale.code)}</strong>{/if}</div>
    <p class="small-note">{tr('anchor')}</p><p class="small-note">{tr('historyOnly')}</p><p class="small-note">{tr('identityNote')}</p>
   </section>
   <section class="panel studio-panel">
    <h3>{tr('step2')}</h3>
    <fieldset class="card-kinds"><legend>{tr('card')}</legend>
     {#each kinds as item}<label class:chosen={kind===item}><input type="radio" name="studio-kind" value={item} bind:group={kind}/><span class="kind-mark" aria-hidden="true">{item==='receipt'?'▤':item==='fan'?'✳':'▦'}</span><span><strong>{tr(item)}</strong><small>{tr(desc(item))}</small></span></label>{/each}
    </fieldset>
    <div class="control-grid">
     <label class="control" for="studio-metric"><span>{tr('metric')}</span><select id="studio-metric" bind:value={metric}>{#each metrics as m}<option value={m}>{tr(m)}</option>{/each}</select></label>
     <label class="control" for="studio-group"><span>{tr('group')}</span><select id="studio-group" bind:value={group}>{#each groups as g}<option value={g}>{tr(g)}</option>{/each}</select></label>
     <label class="control" for="studio-top"><span>{tr('topCount')}</span><select id="studio-top" bind:value={top}>{#each [3,5,10] as n}<option value={n}>{n}</option>{/each}</select></label>
     <label class="control" for="studio-theme"><span>{tr('theme')}</span><select id="studio-theme" value={theme} onchange={e=>cardTheme=e.currentTarget.value as CardTheme}><option value="light">{tr('light')}</option><option value="dark">{tr('dark')}</option></select></label>
    </div>
    <label class="control" for="studio-ratio"><span>{tr('ratio')}</span><select id="studio-ratio" bind:value={ratio}>{#each ratios as r}<option value={r}>{tr(r)} · {dimensions[r].join(' × ')}</option>{/each}</select></label>
    <label class="control" for="studio-lang"><span>{tr('language')}</span><select id="studio-lang" bind:value={cardLanguage}><option value="follow">{tr('follow')}</option>{#each studioLocales as code}<option value={code}>{studioLanguageNames[code]}</option>{/each}</select></label>
   </section>
   <section class="panel studio-panel studio-privacy">
    <h3>{tr('step3')}</h3>
    <span class="field-title">{tr('privacy')}</span>
    <p class="small-note">{tr('privacyControlsHelp')}</p>
    <div class="privacy-list"><p>{tr('included')}</p><p>{tr('never')}</p></div>
    <p class="privacy-warn">{tr('privacyWarn')}</p>
   </section>
  </div>
  <section id="studio-preview-panel" class="studio-preview panel" aria-label={tr('preview')}>
    <div class="preview-title"><div><span class="hero-eyebrow">PREVIEW</span><h3>{tr('preview')}</h3></div><span class="preview-size">{dimensions[ratio].join(' × ')} px</span></div>
    <div class="studio-preview-choices" role="group" aria-label={tr('privacy')}>
      <label class="toggle-row"><input id="studio-names" type="checkbox" bind:checked={showNames}/><span>{tr('showNames')}<small>{tr(showNames?'namesOn':'namesOff')}</small></span></label>
      <label class="toggle-row"><input id="studio-dates" type="checkbox" bind:checked={showDates}/><span>{tr('showDates')}{#if !showDates}<small>{tr('datesOff')}</small>{/if}</span></label>
    </div>
    {#if anchorError===rootKey||loadError===queryKey&&queryKey}
     <div class="preview-placeholder" role="alert"><strong>{tr('loadError')}</strong><button class="outline-button compact" onclick={retry}>{tr('retry')}</button></div>
    {:else if anchor?.key!==rootKey}
     <div class="preview-placeholder" role="status"><span class="spinner"></span>{tr('loading')}</div>
    {:else if !range}
     <div class="preview-placeholder" role="status">{!coverage&&['last7','last30','last90'].includes(preset)?tr('noCoverage'):tr('invalidDates')}</div>
    {:else if !card}
     <div class="preview-placeholder" role="status"><span class="spinner"></span>{tr('loading')}</div>
    {:else if card.empty||data?.stats.events==null}
     <div class="preview-placeholder" role="status">{tr('empty')}</div>
    {:else}
     {#if preview?.card===card}<div class="canvas-stage"><img id="studio-preview-image" class:portrait={ratio==='story'} src={preview.url} alt={tr('preview')} onload={markPreviewLoaded} onerror={()=>{renderError=true;imageLoaded='';}}/></div>{/if}
     {#if renderError}<p class="studio-error" role="alert">{tr('renderError')}</p>{/if}
     <details class="studio-values">
       <summary>{tr('privacy')} · {tr('preview')}</summary>
       <div lang={card.language}><p><strong>{card.title}</strong> · {card.period} · {card.media} · JST</p>
       <p>{card.metric}: <strong>{card.total}</strong></p>
       {#if card.kind==='wall'||card.kind==='receipt'&&card.ratio!=='square'}<ul>{#each card.tiles as t}<li>{t.label}: {t.value}</li>{/each}</ul>{/if}
       <p>{card.rankHeading}</p>
       {#if card.rows.length}<ol>{#each card.rows as row}<li value={row.rank}>{row.name}{row.detail?' · '+row.detail:''}: {row.value}</li>{/each}</ol>{:else}<p>{card.noRanks}</p>{/if}
       <p>{card.source} · {card.zeroLabel}: {card.zeroValue}</p><p>{card.missing}</p><p>{card.coverageNote}</p><p>{card.foot}</p></div>
     </details>
     <p class="small-note">{tr('previewNote')} {tr('rankNote')}</p>
    {/if}
    <div class="save-area">
     <div class="save-disclosure"><span>{tr(showNames?'saveNamesShown':'saveNamesHidden')}</span><span>{tr(showDates?'saveDatesShown':'saveDatesHidden')}</span></div>
     <p class="small-note">{tr('privacyWarn')}</p>
     <button id="studio-save" class="primary-button" disabled={!ready||saving} onclick={save}>{saving?tr('saving'):tr('save')}</button>
     <p class="small-note">{tr('localOnly')}</p>
     {#if notice}<p class:studio-error={notice==='saveError'} role="status">{tr(notice)}</p>{/if}
    </div>
  </section>
 </div>
 {/if}
</section>

<style>
 .studio-root{display:flex;flex-direction:column;gap:16px;min-width:0}
 .studio-hero{display:flex;align-items:center;gap:19px;padding:24px 26px;background:var(--hero);color:var(--hero-ink);border-radius:18px;min-width:0;overflow:hidden}
 .hero-sign{width:58px;height:58px;flex:0 0 58px;display:grid;grid-template-columns:repeat(2,1fr);gap:5px;transform:rotate(-6deg);padding:6px}
 .hero-sign i{display:block;border-radius:6px;background:#9bd4bd}.hero-sign i:nth-child(2){background:#d9ead5}.hero-sign i:nth-child(3){background:#5a9c89}.hero-sign i:nth-child(4){background:#eff6e6}
 .hero-eyebrow{font-size:10px;font-weight:800;letter-spacing:.095em;color:var(--accent-text)}
 .studio-hero .hero-eyebrow{color:var(--hero-muted)}
 .studio-hero h2{font-size:clamp(23px,3.1vw,34px);line-height:1.15;margin:4px 0 6px}
 .studio-hero p{font-size:13px;line-height:1.5;color:var(--hero-muted);overflow-wrap:anywhere}
 .hero-chip{margin-left:auto;align-self:flex-start;flex:none;font-size:10px;letter-spacing:.08em;font-weight:750;border:1px solid var(--hero-muted);color:var(--hero-muted);padding:6px 8px;border-radius:20px}
 .studio-layout{display:grid;grid-template-columns:minmax(270px,.8fr) minmax(0,1.2fr);align-items:start;gap:16px;min-width:0}
 .studio-editor{display:flex;flex-direction:column;gap:12px;min-width:0}
 .studio-panel,.studio-preview{padding:17px;min-width:0}
 .studio-panel{display:flex;flex-direction:column;gap:13px}
 .studio-panel h3,.studio-preview h3{font-size:16px;line-height:1.35}
 .field-title,.control>span,.card-kinds legend{font-size:12px;font-weight:700;color:var(--muted)}
 .control{display:flex;flex-direction:column;gap:5px;min-width:0}
 .control select,.control input{background:var(--surface-muted);border:1px solid var(--border);border-radius:7px;width:100%;padding:8px;min-width:0;max-width:100%;min-height:37px;font-size:12px}
 .control-grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:10px}
 .scope-info{display:grid;grid-template-columns:minmax(84px,.8fr) minmax(0,1.2fr);gap:6px 9px;align-items:baseline;padding:11px 10px;background:var(--surface-muted);border-radius:9px;font-size:11px;overflow-wrap:anywhere}
 .scope-info span{color:var(--muted)}.scope-info strong{font-weight:650}
 .small-note{font-size:12px;line-height:1.5;color:var(--muted);overflow-wrap:anywhere}
 .card-kinds{display:grid;gap:7px;margin:0;padding:0;border:0;min-width:0}
 .card-kinds legend{margin:0 0 7px;padding:0}
 .card-kinds label{display:grid;grid-template-columns:auto 28px minmax(0,1fr);align-items:center;gap:8px;padding:9px;border:1px solid var(--border);border-radius:9px;cursor:pointer;min-width:0}
 .card-kinds label.chosen{background:var(--accent-bg);border-color:var(--accent)}
 .card-kinds input,.toggle-row input{accent-color:var(--accent);margin:0;flex:none}
 .kind-mark{display:grid;place-items:center;height:28px;border-radius:6px;color:var(--accent-text);background:var(--surface);font-size:19px;font-weight:600}
 .card-kinds strong{display:block;font-size:12px;overflow-wrap:anywhere}
 .card-kinds small,.toggle-row small{display:block;font-size:11px;line-height:1.45;color:var(--muted);margin-top:4px;overflow-wrap:anywhere}
 .toggle-row{display:flex;align-items:flex-start;gap:10px;padding:9px;background:var(--surface-muted);border:1px solid var(--border);border-radius:8px;font-size:12px;line-height:1.4;cursor:pointer}
 .toggle-row input{margin-top:2px}
 .privacy-list{font-size:11px;line-height:1.5;display:grid;gap:7px;color:var(--muted);overflow-wrap:anywhere}
 .privacy-warn{font-size:12px;line-height:1.5;background:var(--accent-bg);border-radius:8px;padding:11px;color:var(--ink);overflow-wrap:anywhere}
 .studio-preview{display:flex;flex-direction:column;gap:12px}
 .studio-preview-choices{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:8px}.studio-preview-choices .toggle-row{margin:0}
 .preview-title{display:flex;justify-content:space-between;align-items:center;gap:8px}
 .preview-size{white-space:nowrap;background:var(--surface-muted);border-radius:20px;padding:6px 9px;font-size:11px;font-weight:650;color:var(--muted)}
 .canvas-stage{background:var(--surface-muted);border:1px solid var(--border);border-radius:12px;min-width:0;display:flex;align-items:center;justify-content:center;padding:12px}
 .canvas-stage img{display:block;width:100%;height:auto;max-width:100%;border-radius:8px;box-shadow:0 5px 18px #0002;object-fit:contain}
 .canvas-stage img.portrait{width:min(100%,350px)}
 .preview-placeholder{min-height:240px;display:flex;align-items:center;justify-content:center;flex-direction:column;gap:12px;padding:24px;text-align:center;color:var(--muted);font-size:14px;background:var(--surface-muted);border:1px dashed var(--border);border-radius:10px}
 .studio-values{border:1px solid var(--border);border-radius:8px;padding:10px 12px;font-size:12px;color:var(--muted);overflow-wrap:anywhere}
 .studio-values summary{cursor:pointer;color:var(--ink);font-weight:650}
 .studio-values div{display:grid;gap:5px;margin-top:8px;line-height:1.5}
 .studio-values ul,.studio-values ol{padding-left:23px;margin:4px 0}
 .save-area{display:flex;flex-direction:column;gap:9px;border-top:1px solid var(--border);padding-top:12px}
 .save-disclosure{display:flex;gap:7px;flex-wrap:wrap;font-size:11px;font-weight:700}.save-disclosure span{padding:6px 8px;background:var(--accent-bg);color:var(--accent-text);border-radius:7px}
 .studio-jump{display:none}
 .save-area button{justify-content:center;min-height:42px}
 .save-area p[role=status]{font-size:12px;font-weight:650;color:var(--accent-text)}
 .studio-error,.save-area p.studio-error{color:var(--error);font-size:12px}
 @media(max-width:1100px){.studio-preview-choices{grid-template-columns:1fr}.studio-layout{grid-template-columns:minmax(0,1fr) minmax(0,1.15fr)}.studio-panel,.studio-preview{padding:12px}.control-grid{grid-template-columns:1fr}.control-grid.dates{grid-template-columns:repeat(2,minmax(0,1fr))}}
 @media(max-width:850px){.studio-jump{display:block;align-self:flex-start;flex:none;max-width:110px;overflow-wrap:anywhere;margin-left:auto;font-size:11px;font-weight:700;color:var(--hero-muted);padding:6px 8px;border:1px solid var(--hero-muted);border-radius:7px}.hero-chip{display:none}.studio-layout{grid-template-columns:minmax(0,1fr)}.studio-preview{order:1}.control-grid{grid-template-columns:repeat(2,minmax(0,1fr))}.studio-hero{padding:17px;gap:11px}.hero-sign{width:43px;height:43px;flex-basis:43px}}
 @media(max-width:480px){.studio-jump{max-width:80px}.studio-hero{padding:15px;gap:8px}.hero-sign{width:34px;height:34px;flex-basis:34px;padding:3px;gap:3px}.scope-info{grid-template-columns:1fr}.scope-info strong{margin-bottom:4px}.control-grid.dates{grid-template-columns:1fr}.preview-title{flex-wrap:wrap}.canvas-stage{padding:6px}.preview-size{font-size:10px}}
</style>
