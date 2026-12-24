<script lang="ts">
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
  interface Props {profileId:string;refreshId:number;busyImport:boolean;onRefresh:()=>void;onDetail?:DetailOpen;onYearChange:(year:string)=>void;onRawToggle:(open:boolean)=>void;onRawPage:(delta:number)=>void;raw:Result|null;rawLoading:boolean;rawError:string;artworks:ArtworkMap;onlineItems:OnlineArtworkMap;onlineEnabled:boolean;onlineBusy:boolean;onArtwork:(row:Row,trigger:HTMLElement)=>void;onFind:(row:Row)=>void;onRawRetry:()=>void}
  let {profileId,refreshId,busyImport,onRefresh,onDetail,onYearChange,onRawToggle,onRawPage,raw,rawLoading,rawError,artworks,onlineItems,onlineEnabled,onlineBusy,onArtwork,onFind,onRawRetry}:Props=$props();
  let data=$state<YearReviewData|null>(null),loading=$state(false),error=$state(''),notice=$state(''),year=$state<string>('');
  let rawOpen=$state(false);
  let editor=$state(false),category=$state('top_track'),rank=$state(1),label=$state(''),uri=$state(''),note=$state(''),noteSaving=$state(false),noteError=$state('');
  let seq=0,noteSeq=0,disposed=false;
  let years=$derived((data?.years??[]).slice().sort((a,b)=>b-a));
  let selected=$derived(data?.selectedYear??null);
  let meaningfulOfficial=$derived(Boolean(data?.official?.stats?.some(x=>x.value!=null)||data?.official?.identity?.length||Object.values(data?.official?.ranks??{}).some(rows=>rows?.some(r=>r.name||entityUri(r.uri)))));
  let localAvailable=$derived(Boolean(data?.local?.source));
  let maxMonth=$derived(Math.max(1,...(data?.local?.months??[]).map(r=>typeof r.ms==='number'?r.ms:0)));
  let candidates=$derived(category==='top_track'?data?.local?.tracks??[]:category==='top_artist'?data?.local?.artists??[]:category==='top_album'?data?.local?.albums??[]:[]);
  $effect(()=>{const id=profileId,version=refreshId;untrack(()=>{year='';data=null;noteSeq++;noteSaving=false;notice='';resetRaw();clearEditor();void load(id,undefined,version);});});
  onDestroy(()=>{disposed=true;seq++;});
  async function load(id:string,y:number|undefined,_version:number=0){
    const request=++seq;loading=true;error='';
    try{
      const result=await query(id,'year_review',y?{year:y}:{} ) as YearReviewData;
      if(disposed||request!==seq)return;
      if(!result||!Array.isArray(result.years)||!result.official||!result.local||!Array.isArray(result.personal))throw new Error('Invalid year review');
      data=result;year=result.selectedYear==null?'':String(result.selectedYear);onYearChange(year);
    }catch{if(!disposed&&request===seq)error='年ごとの振り返りを読み込めませんでした。';}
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
    if(!value||value.length>160||!Number.isInteger(r)||r<1||r>20){noteError='名称と順位（1～20）を確認してください。';return;}
    if(link&&(!kind||!entityUri(link)||link.split(':')[1]!==kind)){noteError='この項目に対応する正規Spotify URIを入力してください。';return;}
    noteSaving=true;noteError='';const id=profileId,y=selected,request=++noteSeq;
    try{await putWrappedNote(id,y,category,r,value,link||undefined,note.trim()||undefined);if(!disposed&&request===noteSeq&&id===profileId&&year===String(y)){clearEditor();notice='本人補足を保存しました。公式の順位・数値は変更していません。';void load(id,y);}}
    catch{if(!disposed&&request===noteSeq)noteError='補足を保存できませんでした。入力を確認してください。';}
    finally{if(!disposed&&request===noteSeq)noteSaving=false;}
  }
  async function deleteNote(n:PersonalNote){
    if(noteSaving)return;noteSaving=true;const id=profileId,y=n.year,request=++noteSeq;
    try{await removeWrappedNote(id,y,n.category,n.rank);if(!disposed&&request===noteSeq&&id===profileId&&year===String(y)){notice='本人補足を解除しました。';void load(id,y);}}
    catch{if(!disposed&&request===noteSeq)noteError='補足を解除できませんでした。';}
    finally{if(!disposed&&request===noteSeq)noteSaving=false;}
  }
  async function evidence(kind:string){if(kind!=='club'&&kind!=='role')return;try{await openWrappedEvidence(kind);}catch{notice='Spotify公式の根拠ページを開けませんでした。';}}
  const catName=(key:string)=>noteCategories.find(c=>c[0]===key)?.[1]??key;
  const monthLabel=(m:string|number)=>typeof m==='number'?m+'月':/^\d{4}-\d\d$/.test(m)?Number(m.slice(5))+'月':m;
</script>
<section class="review-toolbar panel" aria-label="振り返りの年度">
  <div><span class="eyebrow">YOUR YEAR / 年次アーカイブ</span><h2>{selected==null?'年ごとの振り返り':String(selected)+'年'}</h2><p class="subtle">公式の記録と、あなたの聴取履歴からの集計を区別して表示します。</p></div>
  <div class="review-controls"><button class="outline-button compact" disabled={loading||years.indexOf(Number(year))===years.length-1||!year} onclick={()=>adjacent(1)}><Icon name="left" size={15}/>前年</button><label class="sr-only" for="review-year">年（JST）</label><select id="review-year" value={year} onchange={e=>selectYear(e.currentTarget.value)} disabled={loading||!years.length}>{#if !years.length}<option value="">年度なし</option>{/if}{#each years as y}<option value={String(y)}>{String(y)}年</option>{/each}</select><button class="outline-button compact" disabled={loading||years.indexOf(Number(year))<=0} onclick={()=>adjacent(-1)}>翌年<Icon name="chevron" size={15}/></button><button class="primary-button compact" disabled={busyImport} onclick={onRefresh}><Icon name="import" size={15}/>公式Wrappedを追加・更新</button></div>
  <p class="subtle review-import-note">Account ZIPまたは公式WrappedのJSONから年次データのみ追加・更新します。他の聴取履歴や画像は変更しません。</p>
  {#if data&&selected!=null}<div class="review-shortcuts" role="group" aria-label="振り返りの項目へ移動">
    <button class="outline-button compact" onclick={()=>goSection('review-official-heading')}>公式Wrapped <small>{data.official.available?'取込済':'未取込'}</small><Icon name="chevron" size={14}/></button>
    <button class="outline-button compact" onclick={()=>goSection('review-local-heading')}>履歴集計 <small>{localAvailable?'あり':'未取込'}</small><Icon name="chevron" size={14}/></button>
    <button class="outline-button compact" onclick={()=>goSection('review-personal-heading')}>本人補足 <small>{number(data.personal.length)} 件</small><Icon name="chevron" size={14}/></button>
  </div>{/if}
</section>
{#if notice}<div class="notice" role="status">{notice}<button class="icon-button" aria-label="通知を閉じる" onclick={()=>notice=''}><Icon name="close" size={15}/></button></div>{/if}
{#if error}<div class="panel"><Empty icon="info" title="振り返りを読み込めませんでした" text={error}><button class="outline-button" onclick={()=>load(profileId,year?Number(year):undefined)}>再試行</button></Empty></div>
{:else if loading&&!data}<div class="panel loading-panel" role="status"><span class="spinner"></span>年ごとのデータを集計しています…</div>
{:else if data&&selected!=null}
  <section class="review-hero" aria-label="履歴から集計した年度">
    <div class="review-hero-head"><span class="eyebrow">YOUR LISTENING / 履歴からの独自集計</span><span class="review-year-number">{String(selected)}</span><h2 id="review-local-heading" tabindex="-1">この年に聴いた音楽</h2><p>{localAvailable?data.local.source==='extended'?'拡張履歴を使用':'通常履歴を使用':'この年の聴取履歴は未取込'}</p></div>
    {#if localAvailable}<div class="review-hero-stats">{#each data.local.stats.filter(m=>m.value!=null).slice(0,6) as m}<div><span>{m.label}</span><strong>{metricValue(m)}</strong></div>{/each}</div>{:else}<p>聴取履歴を取り込むと、公式サマリーがなくても年別の傾向を確認できます。</p>{/if}
    {#if data.local.coverageNote}<p class="review-coverage">{data.local.coverageNote}</p>{/if}
  </section>
  {#if localAvailable}
    {#if data.local.titles?.length}<div class="review-titles">{#each data.local.titles as t}<article class="panel"><span class="eyebrow">独自集計の見どころ</span><strong>{t.title}</strong><p class="subtle">{t.reason}</p></article>{/each}</div>{/if}
    <div class="review-local-grid">
      <ReviewRanks title="よく聴いた曲" rows={data.local.tracks} onDetail={openDetailInYear} onError={m=>notice=m}/>
      <ReviewRanks title="よく聴いたアーティスト" rows={data.local.artists} onDetail={openDetailInYear} onError={m=>notice=m}/>
      <ReviewRanks title="よく聴いたアルバム" rows={data.local.albums} onDetail={openDetailInYear} onError={m=>notice=m}/>
    </div>
    {#if data.local.months.length}<section class="panel review-months"><div class="review-section-heading"><h2>月ごとの聴取時間</h2><span class="subtle">履歴の独自集計 · JST</span></div><div class="review-month-chart" aria-label="月ごとの再生時間">{#each data.local.months as m}<div><span title={typeof m.ms==='number'?duration(m.ms)+' / '+number(m.plays)+' 回':'未記録'} class="review-month-track"><i style:height={typeof m.ms==='number'?Math.max(m.ms===0?0:2,m.ms/maxMonth*100)+'%':'0%'}></i></span><small>{monthLabel(m.month)}</small><strong>{typeof m.ms==='number'?duration(m.ms):'—'}</strong></div>{/each}</div><details class="tech-values"><summary>月別の正確な値</summary><div class="table-scroll"><table><thead><tr><th>月</th><th>再生時間</th><th>再生回数</th></tr></thead><tbody>{#each data.local.months as m}<tr><td>{monthLabel(m.month)}</td><td>{typeof m.ms==='number'?number(m.ms)+' ms':'—'}</td><td>{number(m.plays)} 回</td></tr>{/each}</tbody></table></div></details></section>{/if}
    {#if data.local.previous}<section class="panel review-comparison"><div class="review-section-heading"><h2>前年との比較</h2><span class="subtle">{String(data.local.previous.year)}年 → {String(selected)}年 · 履歴の独自集計</span></div><div class="review-compare-grid">{#each data.local.stats as m}{@const p=data.local.previous.stats.find(x=>x.key===m.key)}{#if p&&m.value!=null&&p.value!=null}<div><span>{m.label}</span><p>{metricValue(p)} <Icon name="chevron" size={14}/> <strong>{metricValue(m)}</strong></p></div>{/if}{/each}</div><p class="subtle">各年の取り込まれた記録の比較です。データの収録範囲が異なる場合があります。</p></section>{/if}
  {/if}
  <section class="review-official panel" aria-label="Spotify公式サマリー">
    <div class="review-section-heading"><div><span class="eyebrow">OFFICIAL / Spotify提供データ</span><h2 id="review-official-heading" tabindex="-1">Spotify公式の振り返り</h2><p class="subtle">{data.official.available?'公式の数値・順位をそのまま表示します。独自集計や本人補足とは区別しています。':'この年の公式Wrappedはまだ取り込まれていません。'}</p></div><span class="chip">{data.official.available?'公式データあり':'未取込'}</span></div>
    {#if data.official.stats?.some(m=>m.value!=null)}<div class="review-official-stats">{#each data.official.stats.filter(m=>m.value!=null) as m}<div><span>{m.label}</span><strong>{metricValue(m)}</strong></div>{/each}</div>{/if}
    {#if data.official.identity?.length}<div class="review-identities">{#each data.official.identity.filter(x=>x.value) as item}<article><span>{item.label} · {item.source==='personal'?'本人補足':'公式'}</span><strong>{item.value}</strong>{#if 'rawCode' in item||'nameEvidence' in item}<details><summary>提供コード・根拠</summary><p class="subtle">{String((item as any).rawCode??'')} · {String((item as any).nameEvidence??'')}</p>{#if (item.category==='club'||item.category==='role')&&(item as any).evidenceUrl}<button class="text-button compact" onclick={()=>evidence(item.category)}>Spotify公式の根拠を開く <Icon name="external" size={12}/></button>{/if}</details>{/if}</article>{/each}</div>{/if}
    {#if data.official.available}
      {#if (data.official as any).extendedFieldsPresent===false}<p class="review-missing"><Icon name="info" size={16}/><span>以前の取込で保存されなかった項目があります。同じ公式Wrappedを追加・更新すると、提供されている情報を確認できます。</span></p>{/if}
      <div class="review-local-grid">{#each [['tracks','トップ曲'],['artists','トップアーティスト'],['albums','トップアルバム'],['genres','トップジャンル']] as item}{@const ranks=data.official.ranks[item[0] as keyof typeof data.official.ranks]??[]}{#if ranks.some(r=>r.name||entityUri(r.uri))}<ReviewRanks title={item[1]} rows={ranks} official onDetail={openDetailInYear} onError={m=>notice=m}/>{/if}{/each}</div>
      {#if data.official.monthlyArtists?.some(r=>r.name)}<details class="review-monthly-artists"><summary>月別トップアーティスト（提供済み名称）</summary><div>{#each data.official.monthlyArtists.filter(r=>r.name) as r}<p><span>{String(r.month??'')}</span><strong>{r.name}</strong></p>{/each}</div></details>{/if}
      {#if data.official.ranks.genres?.some(r=>!r.name&&r.identifier)}<details class="review-concepts"><summary>名称が提供されていない公式ジャンル順位・概念ID</summary>{#each data.official.ranks.genres.filter(r=>!r.name&&r.identifier) as r}<div><strong>{String(r.rank)}位</strong><code>{String(r.identifier)}</code>{#if r.nameCandidate}<p class="subtle">同年度の参考候補：{String(r.nameCandidate)}（公式名称ではありません）{r.candidateEvidence?' · '+String(r.candidateEvidence):''}</p>{/if}<button class="text-button compact" onclick={()=>{editor=true;category='top_genre';rank=Number(r.rank??1);label='';uri='';note='';}}>この順位を本人補足</button></div>{/each}</details>{/if}
      {#if missingTotal()}<p class="review-missing"><Icon name="info" size={17}/><span>公式データに名称が含まれない順位が {missingTotal()} 件あります。推測して表示せず、必要なら下の本人補足で名称を追加できます。</span></p>{/if}
      {#if !meaningfulOfficial}<p class="subtle">提供された値は識別子中心です。名称のない項目は推測しません。元の記録は下の明細から確認できます。</p>{/if}
    {/if}
  </section>
  <section class="panel review-personal" aria-label="本人補足">
    <div class="review-section-heading"><div><h2 id="review-personal-heading" tabindex="-1">本人補足</h2><p class="subtle">公式アプリで見たジャンル・称号・順位などを任意で記録。公式値は変更しません。</p></div><button class="outline-button compact" onclick={()=>editor=!editor}><Icon name="plus" size={15}/>{editor?'入力を閉じる':'補足を追加'}</button></div>
    {#if data.personal.length}<div class="personal-note-list">{#each data.personal as n}<article><div><small>{catName(n.category)}{isRank(n.category)?' '+n.rank+'位':''} · 本人補足</small><strong>{n.label}</strong>{#if n.note}<p class="subtle">{n.note}</p>{/if}</div><button class="text-button compact" disabled={noteSaving} onclick={()=>edit(n)}>編集</button><button class="outline-button compact" disabled={noteSaving} onclick={()=>deleteNote(n)}>解除</button></article>{/each}</div>{:else}<p class="subtle">補足はまだありません。</p>{/if}
    {#if editor}<form class="personal-note-form" onsubmit={saveNote}>
      <label>項目<select bind:value={category} onchange={()=>{rank=1;uri='';}}>{#each noteCategories as c}<option value={c[0]}>{c[1]}</option>{/each}</select></label>
      {#if isRank(category)}<label>順位<input type="number" min="1" max="20" bind:value={rank} required/></label>{/if}
      {#if candidates.length}<label>取込済み名称を入力に使う（任意）<select onchange={e=>useCandidate(e.currentTarget.value)}><option value="">候補を選ぶ</option>{#each candidates as c,i}<option value={String(i)}>{c.name??'名称なし'}{c.artist?' · '+c.artist:''}</option>{/each}</select></label>{/if}
      <label>名称<input required maxlength="160" bind:value={label} placeholder="公式画面で確認した名称など"/></label>
      {#if uriKind(category)}<label>正規Spotify URI（任意）<input maxlength="100" bind:value={uri} placeholder={'spotify:'+uriKind(category)+':…'}/></label>{/if}
      <label>メモ（任意）<textarea maxlength="500" bind:value={note} rows="2"></textarea></label>
      <div><button class="primary-button" type="submit" disabled={noteSaving}>本人補足を保存</button><button class="outline-button" type="button" onclick={clearEditor}>取り消す</button></div>
    </form>{/if}
    {#if noteError}<p class="error-text" role="alert">{noteError}</p>{/if}
  </section>
  <details class="panel review-raw results-section" ontoggle={openRaw}><summary>元の公式サマリー明細（確認用）</summary><p class="subtle">公式エクスポートの提供値を確認できます。</p>
    {#if rawLoading}<p class="subtle">読み込み中…</p>{:else if rawError}<p class="error-text">{rawError}</p><button class="outline-button" onclick={onRawRetry}>再試行</button>{:else if raw?.rows.length}<DataTable rows={raw.rows} columns={raw.columns} tracks={true} showArtwork={true} {artworks} {onlineItems} {onlineEnabled} {onlineBusy} {onArtwork} {onFind} onDetail={openDetailInYear} onError={m=>notice=m}/><div class="pagination"><span>{number(raw.offset+1)}–{number(raw.offset+raw.rows.length)} / {number(raw.total)} 件</span><div><button class="outline-button compact" disabled={rawLoading||raw.offset===0} onclick={()=>onRawPage(-1)}>前へ</button><button class="outline-button compact" disabled={rawLoading||raw.offset+raw.rows.length>=raw.total} onclick={()=>onRawPage(1)}>次へ</button></div></div>{:else if raw}<p class="subtle">元の公式記録はありません。</p>{/if}
  </details>
{:else if data}<div class="panel"><Empty icon="wrapped" title="年ごとの記録はまだありません" text="公式Wrappedや聴取履歴を取り込むと、年別に振り返ることができます。"/></div>{/if}
