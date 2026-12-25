<script lang="ts">
  import {locale,message,setLanguage,languageOptions} from "./lib/i18n";
  // Original API payload is retained; translation never triggers a new query.

  import { onMount, tick, untrack } from 'svelte';
  import { profiles, createProfile, pickAndImport, pickAndRefreshWrapped, pickAndRefreshTechnical, status, cancel, query, mark, artworkLookup, onlineArtworkEnabled, setOnlineArtwork, onlineArtworkLookup, cancelOnlineArtwork, onlineArtworkPause, onlineArtworkResume, onlineArtworkCached, type OnlineArtworkPause, type OnlineArtworkItem, type ArtworkKey, type Profile, type Job } from './lib/bridge';
  import { views, getViews, type View, type Result, type Theme, type Row, validDate, daysBefore, jstDate, number, titleText, trackId } from './lib/model';
  import Icon from './lib/Icon.svelte';
  import Sidebar from './lib/Sidebar.svelte';
  import Empty from './lib/Empty.svelte';
  import Stats from './lib/Stats.svelte';
  import DataTable from './lib/DataTable.svelte';
  import TimelineExplorer from './lib/TimelineExplorer.svelte';
  import DetailDialog from './lib/DetailDialog.svelte';
  import YearReview from './lib/YearReview.svelte';
  import HabitsView from './lib/HabitsView.svelte';
  import TimeMachineView from './lib/TimeMachineView.svelte';
  import RetentionView from './lib/RetentionView.svelte';
  import MixView from './lib/MixView.svelte';
  import HistoryUpdateDialog from './lib/HistoryUpdateDialog.svelte'; import PlaylistRestoreDialog from './lib/PlaylistRestoreDialog.svelte'; import {playlistName,playlistStatus,type PlaylistReturn,type PlaylistSort} from './lib/playlist';
  import AtlasStudio from './lib/studio/AtlasStudio.svelte';
  import type {Period} from './lib/advanced';
  import {exactTimeScope,type DetailTarget,type DetailOpen} from './lib/detail';
  import TechnicalCharts from './lib/TechnicalCharts.svelte';
  import ImportResultSummary from './lib/ImportResultSummary.svelte';
  import {dayEpoch,epochDay,DAY,type TimelineBookmark} from './lib/timeline';
  import DiscoveryCards from './lib/DiscoveryCards.svelte';
  import ArtworkDialog from './lib/ArtworkDialog.svelte';
  import ArtworkNetworkSettings from './lib/ArtworkNetworkSettings.svelte';
  import {rowArtworkKey,artworkToken,artworkData,onlineAlbumKey,onlineImage,onlineItemFor,isArtworkPause,type ArtworkMap,type OnlineArtworkMap} from './lib/artwork';

  const pageSize = 40;
  let profileList = $state<Profile[]>([]);
  let profileId = $state('');
  let profilesLoading = $state(true);
  let profileError = $state('');
  let creating = $state(false);
  let createBusy = $state(false);
  let newName = $state('');
  let createInput = $state<HTMLInputElement>();
  let createTrigger = $state<HTMLButtonElement>();
  let importTrigger = $state<HTMLButtonElement>();
  let updateTrigger=$state<HTMLButtonElement>();
  let updateOpen=$state(false);
  let restoreOpen=$state(false);
  let restoreTrigger=$state<HTMLButtonElement>();
  let playlistSort=$state<PlaylistSort>('id');
  let openedPlaylist=$state<Row|null>(null);
  let pendingListReturn:(PlaylistReturn&{profile:string;sort:PlaylistSort})|null=null;
  let periodJump=$state(false);
  let studioRange=$state<Period|null>(null);
    let studioOrigin=$state<{view:View;from:string;to:string;preset:string;scroll:number;detail:typeof detail;offset:number;search:string;q:string;media:string;group:string;metric:string;sort:string;listId:number|undefined;year:string;historyUri:string;historyLabel:string;periodJump:boolean;historyOrigin:typeof historyOrigin;playlistReturn:typeof playlistReturn;timeline:TimelineBookmark|null}|null>(null);
  let timelineBookmark=$state<TimelineBookmark|null>(null);
  let timelineRestore=$state<TimelineBookmark|null>(null);let studioYearRestore=$state<string|undefined>();
  let pendingStudioReturn:{view:View;profile:string;scroll:number}|null=null;
  let view = $state<View>('overview');
  let result = $state<Result | null>(null);
  let displayResult=$derived($locale.localize(result));
  let loading = $state(false);
  let queryError = $state('');
  let statusMessage = $state('');
  let offset = $state(0);
  let refreshId = $state(0);
  let search = $state('');
  let q = $state('');
  let from = $state('');
  let to = $state('');
  let preset = $state('all');
  let listeningPeriod={from:'',to:'',preset:'all'};
  let technicalPeriod={from:'',to:'',preset:'all'};
  let coverage=$state<{from:string|null;to:string|null}|null>(null);
  let coverageLoading=$state(false);
  let coverageError=$state(false);
  let coverageSeq=0;
  let coverageScope=$derived<'technical'|'listening'>(view==='technical'?'technical':'listening');
  let historyUri=$state('');
  let historyLabel=$state('');
  let historyOrigin=$state<{
    view:View;offset:number;search:string;q:string;from:string;to:string;preset:string;media:string;
    group:string;metric:string;sort:string;listId:number|undefined;year:string;historyUri:string;historyLabel:string;
    playlistReturn:PlaylistReturn|null;scroll?:number;trigger?:HTMLElement;
  }|null>(null);
  let playlistReturn=$state<PlaylistReturn|null>(null);
  let media = $state('');
  let coverageMedia=$derived(coverageScope==='technical'?'':view==='retention'?'music':media);
  let group = $state('track');
  let metric = $state('plays');
  let sort = $state('newest');
  let year = $state('');
  let wrappedRawOpen=$state(false);
  let detail=$state<{profile:string;target:DetailTarget;name:string;from:string;to:string;media:string;fromAt?:string;toAtExclusive?:string;scopeQ?:string;trigger:HTMLElement}|null>(null);
  let wrappedYears = $state<number[]>([]);
  let listId = $state<number | undefined>(undefined);
  let activePlaylist=$derived(displayResult?.view==='playlists'&&displayResult.playlist?.listId===listId?displayResult.playlist:$locale.localize(openedPlaylist));
  let activePlaylistName=$derived(playlistName(activePlaylist,listId,$locale));
  let techSection = $state('metrics');
  let techMetric = $state('bitrate_bps');
  let techGrain = $state('week');
  let discoverySection = $state('new');
  let job = $state<Job | null>(null);
  let displayJob=$derived($locale.localize(job));
  let jobId = $state('');
  let picking = $state(false);
  let cancelling = $state(false);
  let pendingMarks = $state<string[]>([]);
  let artworks = $state<ArtworkMap>({});
  let artworkEpoch = $state(0);
  let artworkError = $state('');
  let manualReady = $state(false);
  let onlineItems = $state<OnlineArtworkMap>({});
  let onlineEnabled = $state(false);
  let onlineBusy = $state(false);
  let onlineCount = $state(0);
  let onlineTotal = $state(0);
  let onlineFailures = $state(0);
  let onlineFound = $state(0);
  let onlineMissing = $state(0);
  let onlineAmbiguous = $state(0);
  let onlineDeferred = $state(0);
  let networkPause = $state<OnlineArtworkPause|null>(null);
  let pauseCheckError = $state('');
  let widePaused = $state(false);
  let resuming = $state(false);
  let retryGranted:{id:string;version:number}|null=null;
  let cacheOwner='';
  const sessionImages = new Map<string,{item:OnlineArtworkItem;expiresAt:number}>();
  const imageCacheTtl=30*60*1000;
  const imageCacheLimit=32;
  let onlineRetry = $state(0);
  let prefOwner = $state('');
  let prefLoading = $state(true);
  let prefSaving = $state(false);
  let prefError = $state('');
  let retryOff = $state(false);
  let prefRequest=0,onlineRequest=0;
  let runningOwner='';
  const cancellations=new Map<string,Promise<void>>();
  let resultOwner = $state('');
  let artDialog = $state<{profile:string;title:string;key:ArtworkKey;trigger:HTMLElement}|null>(null);
  let artRequest=0;
  let theme = $state<Theme>('system');
  let systemDark = $state(false);
  let dark = $derived(theme==='dark' || (theme==='system' && systemDark));
  let meta = $derived(getViews($locale).find(v=>v.id===view)!);
  let temporal = $derived(['overview','rankings','history','technical','habits','retention'].includes(view));
  let searchable = $derived(['rankings','history','library','playlists'].includes(view));
  let dateError = $derived(!validDate(from)||!validDate(to)||(from&&to&&from>to) ? $locale.t("ui.app.001") : '');
  let currentProfile = $derived(profileList.find(p=>p.id===profileId));
  let jobRunning = $derived(Boolean(jobId && (!job || job.phase==='running')));
  let busyImport = $derived(picking||jobRunning||updateOpen||restoreOpen);
  let canTrack = $derived(view==='history'||view==='library'||(view==='wrapped'&&wrappedRawOpen)||(view==='rankings'&&group==='track')||(view==='playlists'&&listId!==undefined));
  let onlinePage = $derived(canTrack || (view==='rankings'&&group==='album') || (view==='discovery'&&discoverySection!=='evaluation'));
  let displayLimit = $derived(onlineEnabled&&prefOwner===profileId&&onlinePage&&!widePaused?8:pageSize);
  let showArtwork = $derived(canTrack || (view==='rankings'&&group==='album') || (view==='discovery'&&discoverySection==='unverified'&&Boolean(result?.rows.some(rowArtworkKey))));
  let isCards = $derived(view==='discovery'&&['new','unlabelled','rediscovery'].includes(discoverySection));
  let hasChart = $derived(view==='technical'&&Boolean(result?.charts?.length));
  let requestSeq=0;
  let shownQuery:{id:string;view:View;signature:string}|null=null;
  let disposed=false;
  let pollTimer: ReturnType<typeof setTimeout> | undefined;

  const techMetrics = $derived([
    ['bitrate_bps',$locale.t("ui.app.002")],
    ['target_bitrate_bps',$locale.t("ui.app.003")],
    ['wifi_bps',$locale.t("ui.app.004")],
    ['cellular_bps',$locale.t("ui.app.005")],
    ['selected_wifi_bps',$locale.t("ui.app.006")],
    ['selected_cellular_bps',$locale.t("ui.app.007")],
    ['cdn_bytes',$locale.t("ui.app.008")],['cache_bytes',$locale.t("ui.app.009")],['ap_bytes',$locale.t("ui.app.010")],
    ['transfer_ms',$locale.t("ui.app.011")],['resolve_ms',$locale.t("ui.app.012")],['stutter',$locale.t("ui.app.013")],['playback_error',$locale.t("ui.app.014")],['fatal',$locale.t("ui.app.015")],['retry',$locale.t("ui.app.016")],['wifi_bytes',$locale.t("ui.app.017")],['carrier_bytes',$locale.t("ui.app.018")],['ethernet_bytes',$locale.t("ui.app.019")],['unknown_bytes',$locale.t("ui.app.020")],['download_ms',$locale.t("ui.app.021")],['cdn_resolve_ms',$locale.t("ui.app.022")]
  ]);
  const techSections=$derived([['metrics',$locale.t("ui.app.023")],['series',$locale.t("ui.app.024")],['network',$locale.t("ui.app.025")],['routes',$locale.t("ui.app.026")],['devices',$locale.t("ui.app.027")],['quality',$locale.t("ui.app.028")]]);
  const discoverySections=$derived([['new',$locale.t("ui.app.029")],['unlabelled',$locale.t("ui.app.030")],['rediscovery',$locale.t("ui.app.031")],['unverified',$locale.t("ui.app.032")],['evaluation',$locale.t("ui.app.033")]]);
  const themeChoices: {value: Theme;icon: string;label: string}[] = $derived([
    {value:'system',icon:'system',label:$locale.t("ui.app.034")},
    {value:'light',icon:'sun',label:$locale.t("ui.app.035")},
    {value:'dark',icon:'moon',label:$locale.t("ui.app.036")}
  ]);

  function setTheme(t:Theme) {
    theme=t; try{localStorage.setItem('atlas-next-theme',t);}catch{}
  }
  async function loadProfiles() {
    profilesLoading=true;profileError='';
    try{
      profileList=await profiles();
      if(!profileList.some(p=>p.id===profileId)) profileId=profileList[0]?.id??'';
    }catch{profileError=message("ui.app.037");}
    finally{profilesLoading=false;}
  }
  onMount(()=>{
    try {
      const t=localStorage.getItem('atlas-next-theme');
      if(t==='light'||t==='dark'||t==='system') theme=t;
    }catch{}
    const m=matchMedia('(prefers-color-scheme: dark)');
    systemDark=m.matches;
    const update=(e:MediaQueryListEvent)=>systemDark=e.matches;
    m.addEventListener('change',update);
    void loadProfiles();
    return ()=>{disposed=true;requestSeq++;coverageSeq++;artRequest++;prefRequest++;clearOnlineView();clearTimeout(pollTimer);m.removeEventListener('change',update);};
  });
  $effect(()=>{
    const d=dark; document.documentElement.dataset.theme=d?'dark':'light';
  });
  $effect(()=>{
    const entered=search;
    const t=setTimeout(()=>{const value=entered.trim();if(q!==value){q=value;offset=0;}},240);
    return ()=>clearTimeout(t);
  });
  $effect(()=>{
    const id=profileId,v=view,version=refreshId;
    if(!id||['overview','habits','time_machine','retention','mix','studio'].includes(v)||(v==='wrapped'&&!wrappedRawOpen)){requestSeq++;result=null;loading=false;queryError='';return;}
    const opts:Record<string,unknown>={offset,limit:displayLimit};
    if(temporal){
      if(dateError){requestSeq++;result=null;loading=false;queryError='';return;}
      if(from)opts.from=from;if(to)opts.to=to;if(media&&v!=='technical')opts.media=media;
    }
    if(searchable&&q)opts.q=q;
    if(v==='rankings'){opts.group=group;opts.metric=metric;}
    if(v==='history'){opts.sort=sort;if(historyUri)opts.uri=historyUri;}
    if(v==='wrapped'&&year)opts.year=Number(year);
    if(v==='playlists'){if(listId!==undefined)opts.listId=listId;else opts.sort=playlistSort;}
    if(v==='technical'){opts.section=techSection;opts.grain=techGrain;if(techSection==='series')opts.metric=techMetric;}
    if(v==='discovery')opts.section=discoverySection;
    untrack(()=>{void refresh(id,v,opts,version);});
  });
  $effect(()=>{
    const id=profileId,scope=coverageScope,kind=coverageMedia,revision=refreshId;
    void loadCoverage(id,scope,kind,revision);
  });
  async function loadCoverage(id:string,scope:'listening'|'technical',kind:string,_revision:number){
    const seq=++coverageSeq;coverage=null;coverageLoading=!!id;coverageError=false;
    if(!id)return;
    try{
      const result=await query(id,'coverage',{scope,...(kind?{media:kind}:{})});
      if(disposed||seq!==coverageSeq)return;
      if(!result||(result.to!==null&&typeof result.to!=='string')||(result.from!==null&&typeof result.from!=='string'))throw new Error('Invalid coverage');
      coverage={from:result.from,to:result.to};
      if(preset==='end30'||preset==='end90'){if(coverage.to&&validDate(coverage.to))applyEndPeriod(preset);else{preset='all';from='';to='';offset=0;}}
    }catch{if(!disposed&&seq===coverageSeq)coverageError=true;}
    finally{if(!disposed&&seq===coverageSeq)coverageLoading=false;}
  }
  $effect(()=>{
    const id=profileId,owner=resultOwner,version=artworkEpoch,rows=result?.rows;
    const keys=(showArtwork||isCards)&&owner===id&&rows
      ? rows.slice(0,displayLimit).map(rowArtworkKey).filter((key):key is ArtworkKey=>Boolean(key))
      : [];
    void loadArtworks(id,keys,version);
  });
  async function loadArtworks(id:string,keys:ArtworkKey[],_version:number){
    const seq=++artRequest;
    artworks={};artworkError='';manualReady=false;
    if(!id||!keys.length){manualReady=true;return;}
    const distinct=[...new Map(keys.map(key=>[artworkToken(key),key])).values()];
    try{
      for(let i=0;i<distinct.length;i+=16){
        if(disposed||seq!==artRequest)return;
        const batch=distinct.slice(i,i+16);
        const result=await artworkLookup(id,batch);
        if(disposed||seq!==artRequest)return;
        if(!Array.isArray(result.items)||result.items.length!==batch.length)throw new Error('Invalid artwork response');
        const chunk:ArtworkMap={};
        for(let n=0;n<batch.length;n++){
          const item=result.items[n];
          if(artworkData(item?.data)&&(item.source==='track'||item.source==='album')){
            chunk[artworkToken(batch[n])]=item;
          }
        }
        artworks={...artworks,...chunk};
      }
      if(seq===artRequest&&!disposed)manualReady=true;
    }catch{if(!disposed&&seq===artRequest)artworkError=message("ui.app.038");}
  }
  function queueCancel(id:string){
    const existing=cancellations.get(id)??Promise.resolve();
    const next=existing.catch(()=>{}).then(()=>cancelOnlineArtwork(id)).catch(()=>{});
    cancellations.set(id,next);
    void next.then(()=>{if(cancellations.get(id)===next)cancellations.delete(id);});
    return next;
  }
  function clearOnlineView(){
    onlineRequest++;
    if(runningOwner){const owner=runningOwner;runningOwner='';void queueCancel(owner);}
    onlineItems={};onlineBusy=false;onlineCount=0;onlineTotal=0;onlineFailures=0;onlineFound=0;onlineMissing=0;onlineAmbiguous=0;onlineDeferred=0;
  }
  $effect(()=>{
    const id=profileId;
    void loadPreference(id);
  });
  async function loadPreference(id:string){
    const seq=++prefRequest;
    clearOnlineView();clearImageCache(id);prefOwner='';onlineEnabled=false;prefError='';prefSaving=false;retryOff=false;
    prefLoading=!!id;
    if(!id)return;
    try{
      const enabled=await onlineArtworkEnabled(id);
      if(seq!==prefRequest||disposed)return;
      prefOwner=id;onlineEnabled=enabled===true;
    }catch{
      if(seq===prefRequest&&!disposed){prefOwner=id;prefError=message("ui.app.039");}
    }finally{if(seq===prefRequest&&!disposed)prefLoading=false;}
  }
  async function toggleOnline(enabled:boolean){
    if(!profileId||prefSaving||prefLoading)return;
    const id=profileId,seq=++prefRequest;
    prefError='';prefSaving=true;retryOff=false;
    if(!enabled){onlineEnabled=false;clearOnlineView();clearImageCache(id);widePaused=false;offset=0;}
    try{
      await setOnlineArtwork(id,enabled);
      if(disposed||seq!==prefRequest||id!==profileId)return;
      prefOwner=id;onlineEnabled=enabled;offset=0;
    }catch{
      if(!disposed&&seq===prefRequest&&id===profileId){
        onlineEnabled=false;clearOnlineView();clearImageCache(id);widePaused=false;
        retryOff=!enabled;
        prefError=enabled?message("ui.app.040"):message("ui.app.041");
      }
    }finally{if(!disposed&&seq===prefRequest&&id===profileId)prefSaving=false;}
  }
  function clearImageCache(id:string){
    sessionImages.clear();cacheOwner=id;retryGranted=null;
  }
  function rememberImage(item:OnlineArtworkItem,id:string){
    if(cacheOwner!==id||item.status==='deferred'||item.status==='disabled')return;
    const token=artworkToken(item.key);
    sessionImages.delete(token);sessionImages.set(token,{item,expiresAt:Date.now()+imageCacheTtl});
    while(sessionImages.size>imageCacheLimit){
      const oldestError=[...sessionImages].find(([,entry])=>entry.item.status==='error')?.[0];
      const oldest=oldestError??sessionImages.keys().next().value;
      if(oldest===undefined)break;
      sessionImages.delete(oldest);
    }
  }
  function deferredItem(key:ArtworkKey):OnlineArtworkItem {
    return {key,source:null,data:null,mbid:null,status:'deferred'};
  }
  function publishOnline(map:OnlineArtworkMap,total:number){
    onlineItems=map;onlineTotal=total;
    const values=Object.values(map);
    const found=values.filter(i=>i.status==='found').length;
    const missing=values.filter(i=>i.status==='missing').length;
    const ambiguous=values.filter(i=>i.status==='ambiguous').length;
    const failures=values.filter(i=>i.status==='error').length;
    const deferred=values.filter(i=>i.status==='deferred'||i.status==='disabled').length;
    onlineFound=found;onlineMissing=missing;onlineAmbiguous=ambiguous;onlineFailures=failures;onlineDeferred=deferred;
    onlineCount=found+missing+ambiguous+failures;
  }
  function fillDeferred(keys:ArtworkKey[],map:OnlineArtworkMap,id:string){
    for(const key of keys){
      const token=artworkToken(key);
      if(!map[token])map[token]=deferredItem(key);
    }
    publishOnline({...map},keys.length);
  }
  async function restoreCached(id:string,keys:ArtworkKey[],map:OnlineArtworkMap,seq:number){
    const pending=keys.filter(key=>{
      const status=map[artworkToken(key)]?.status;
      return !status||status==='deferred'||status==='disabled';
    });
    try{
      for(let i=0;i<pending.length;i+=8){
        if(disposed||seq!==onlineRequest)return;
        const batch=pending.slice(i,i+8);
        // Dedicated Rust cache command: cannot initiate network requests even
        // when a pause deadline elapses or a different scope resumes.
        const response=await onlineArtworkCached(id,batch);
        if(disposed||seq!==onlineRequest)return;
        if(!Array.isArray(response.items)||response.items.length!==batch.length||(response.pause!==null&&!isArtworkPause(response.pause)))throw new Error('Invalid cache');
        if(response.pause)networkPause=response.pause;
        for(let n=0;n<batch.length;n++){
          const key=batch[n],item=response.items[n];
          if(item?.key&&artworkToken(item.key)===artworkToken(key)&&
            ((item.status==='found'&&onlineImage(item))||item.status==='missing'||item.status==='ambiguous')){
            map[artworkToken(key)]=item;rememberImage(item,id);
          }
        }
        publishOnline({...map},keys.length);
      }
    }catch{
      if(!disposed&&seq===onlineRequest&&!networkPause)
        pauseCheckError=message("ui.app.042");
    }
    if(!disposed&&seq===onlineRequest)fillDeferred(keys,map,id);
  }
  async function retryOnlineArtwork(){
    if(!onlineEnabled||!onlinePage||onlineBusy||resuming||widePaused||!profileId)return;
    if(networkPause&&Date.now()<networkPause.retryAt)return;
    const id=profileId,seq=onlineRequest;
    resuming=true;
    try{
      const current=await onlineArtworkResume();
      if(disposed||id!==profileId||seq!==onlineRequest||!onlineEnabled)return;
      if(current!==null){
        if(!isArtworkPause(current))throw new Error('Invalid pause');
        networkPause=current;return;
      }
      networkPause=null;pauseCheckError='';
      retryGranted={id,version:onlineRetry+1};onlineRetry++;
    }catch{
      if(!disposed&&id===profileId&&seq===onlineRequest)
        pauseCheckError=message("ui.app.043");
    }finally{if(!disposed)resuming=false;}
  }
  function changeWide(value:boolean){
    if(!onlineEnabled||!onlinePage)return;
    clearOnlineView();retryGranted=null;widePaused=value;
    if(value)offset=Math.floor(offset/pageSize)*pageSize;
  }
  $effect(()=>{
    const id=profileId,enabled=onlineEnabled&&prefOwner===id,ready=manualReady,owner=resultOwner,rows=result?.rows,version=onlineRetry,wide=widePaused;
    const keys=enabled&&ready&&owner===id&&result?.limit===displayLimit&&(showArtwork||isCards)&&rows
      ? rows.slice(0,displayLimit).map(rowArtworkKey).filter((k):k is ArtworkKey=>Boolean(k))
        .filter(k=>!artworkData(artworks[artworkToken(k)]?.data))
        .map(onlineAlbumKey).filter((k):k is ArtworkKey=>Boolean(k))
      : [];
    void loadOnline(id,keys,version,wide);
  });
  async function loadOnline(id:string,keys:ArtworkKey[],version:number,wide:boolean){
    clearOnlineView();
    const seq=onlineRequest;
    if(!keys.length||!id)return;
    // All cached images belong to the current profile. The map is bounded and is
    // discarded on profile changes, disabling online artwork and fresh import.
    if(cacheOwner!==id)clearImageCache(id);
    const explicit=retryGranted?.id===id&&retryGranted.version===version;
    if(explicit)retryGranted=null;
    const distinct=[...new Map(keys.map(k=>[artworkToken(k),k])).values()].slice(0,wide?pageSize:8);
    const map:OnlineArtworkMap={};
    for(const key of distinct){
      const token=artworkToken(key),entry=sessionImages.get(token);
      if(entry&&entry.expiresAt<=Date.now())sessionImages.delete(token);
      const cached=entry&&entry.expiresAt>Date.now()?entry.item:undefined;
      if(cached&&(cached.status==='found'||cached.status==='missing'||cached.status==='ambiguous'||(!explicit&&cached.status==='error')))map[token]=cached;
    }
    publishOnline({...map},distinct.length);
    if(wide){await restoreCached(id,distinct,map,seq);return;}
    if(distinct.every(k=>map[artworkToken(k)]))return;
    onlineBusy=true;
    await (cancellations.get(id)??Promise.resolve());
    if(disposed||seq!==onlineRequest)return;
    try{
      // Reading the pause state never sends an external request. An expired
      // pause remains a gate until the user explicitly calls resume.
      let current:OnlineArtworkPause|null;
      try{
        const reply=await onlineArtworkPause();
        if(reply!==null&&!isArtworkPause(reply))throw new Error('Invalid pause');
        current=reply;
      }catch{
        if(disposed||seq!==onlineRequest)return;
        pauseCheckError=message("ui.app.044");
        fillDeferred(distinct,map,id);return;
      }
      if(disposed||seq!==onlineRequest)return;
      if(current)networkPause=current;
      if(networkPause||pauseCheckError){await restoreCached(id,distinct,map,seq);return;}
      const pending=distinct.filter(k=>!map[artworkToken(k)]);
      runningOwner=id;
      for(let i=0;i<pending.length;i+=2){
        if(disposed||seq!==onlineRequest)return;
        const batch=pending.slice(i,i+2);
        let response:{items:OnlineArtworkItem[];pause:OnlineArtworkPause|null};
        try{
          response=await onlineArtworkLookup(id,batch);
          if(!Array.isArray(response.items)||response.items.length!==batch.length||(response.pause!==null&&!isArtworkPause(response.pause)))throw new Error('Invalid response');
        }catch{
          if(disposed||seq!==onlineRequest)return;
          pauseCheckError=message("ui.app.045");
          fillDeferred(distinct,map,id);return;
        }
        if(disposed||seq!==onlineRequest)return;
        let invalid=false;
        for(let n=0;n<batch.length;n++){
          const item=response.items[n],key=batch[n];
          const match=['found','ambiguous','missing','error','disabled','deferred'].includes(item?.status)&&item?.key&&artworkToken(item.key)===artworkToken(key);
          // A malformed "found" response is not rendered as a URL or counted
          // as a successful image. The reported attempted response failed validation.
          const safe:OnlineArtworkItem=match
            ? item.status==='found'&&!onlineImage(item)?{key,source:null,data:null,mbid:null,status:'error'}:item
            : deferredItem(key);
          if(!match)invalid=true;
          map[artworkToken(key)]=safe;rememberImage(safe,id);
        }
        publishOnline({...map},distinct.length);
        if(response.pause){
          networkPause=response.pause;
          // No subsequent live batches. Restore only already cached results.
          await restoreCached(id,distinct,map,seq);
          return;
        }
        if(invalid||response.items.some(item=>item.status==='deferred'||item.status==='disabled')){
          pauseCheckError=message("ui.app.046");
          fillDeferred(distinct,map,id);
          return;
        }
      }
    }finally{
      if(!disposed&&seq===onlineRequest){runningOwner='';onlineBusy=false;}
    }
  }
  function openArtwork(row:Row,trigger:HTMLElement){
    const key=rowArtworkKey(row);
    if(!key||!profileId||resultOwner!==profileId)return;
    artDialog={profile:profileId,title:titleText(row),key,trigger};
  }
  async function closeArtwork(){
    const trigger=artDialog?.trigger;
    artDialog=null;
    await tick();
    if(trigger?.isConnected)trigger.focus();
  }
  async function refresh(id:string,v:View,opts:Record<string,unknown>,_version:number) {
    const seq=++requestSeq;
    const signature=JSON.stringify({...opts,offset:0});
    const keep=v==='technical'&&resultOwner===id&&result?.view===v&&shownQuery?.id===id&&shownQuery.view===v&&shownQuery.signature===signature;
    loading=true;queryError='';
    if(!keep){result=null;resultOwner='';artRequest++;artworks={};manualReady=false;clearOnlineView();}
    try{
      const response=await query(id,v,opts);
      if(seq!==requestSeq||disposed)return;
      if(!response||!Array.isArray(response.rows)||!Array.isArray(response.columns))throw new Error('Invalid response');
      shownQuery={id,view:v,signature};resultOwner=id;result=response as Result;void restoreStudioScroll();if(v==="playlists"&&opts.listId===undefined)void restorePlaylistScroll(id,opts);
      if(v==='wrapped' && Array.isArray(response.years))wrappedYears=response.years;
      if(response.total>0 && opts.offset && response.rows.length===0){offset=0;}
    }catch{if(seq===requestSeq&&!disposed)queryError=message("ui.app.047");}
    finally{if(seq===requestSeq&&!disposed)loading=false;}
  }
  function navigate(next:View){
    if(next===view)return;
    detail=null;wrappedRawOpen=false;periodJump=false;studioRange=null;studioOrigin=null;timelineBookmark=null;timelineRestore=null;studioYearRestore=undefined;pendingStudioReturn=null;
    if(view==='technical'||next==='technical'){
      if(view==='technical'){technicalPeriod={from,to,preset};({from,to,preset}=listeningPeriod);}
      else{listeningPeriod={from,to,preset};({from,to,preset}=technicalPeriod);}
    }
    historyUri='';historyLabel='';historyOrigin=null;playlistReturn=null;openedPlaylist=null;pendingListReturn=null;
    window.scrollTo({top:0,left:0,behavior:'instant'});
    artRequest++;artworks={};manualReady=false;clearOnlineView();retryGranted=null;artDialog=null;
    view=next;offset=0;search='';q='';listId=undefined;statusMessage='';
  }
  function changeProfile(id:string){
    if(busyImport||id===profileId)return;
    detail=null;wrappedRawOpen=false;periodJump=false;studioRange=null;studioOrigin=null;timelineBookmark=null;timelineRestore=null;studioYearRestore=undefined;pendingStudioReturn=null;
    artRequest++;artworks={};manualReady=false;clearOnlineView();clearImageCache(id);widePaused=false;resultOwner='';artDialog=null;
    prefRequest++;prefOwner='';onlineEnabled=false;prefLoading=true;prefSaving=false;
    historyUri='';historyLabel='';historyOrigin=null;playlistReturn=null;openedPlaylist=null;pendingListReturn=null;
    from='';to='';preset='all';media='';listeningPeriod={from:'',to:'',preset:'all'};technicalPeriod={from:'',to:'',preset:'all'};
    profileId=id;offset=0;search='';q='';listId=undefined;playlistSort='id';year='';wrappedYears=[];statusMessage='';
  }
  async function showCreate(){
    creating=!creating;newName='';statusMessage='';
    await tick();if(creating)createInput?.focus();
  }
  async function dismissCreate(){
    creating=false;newName='';await tick();createTrigger?.focus();
  }
  async function create(event:SubmitEvent){
    event.preventDefault();
    if(!newName.trim()||busyImport||createBusy)return;
    createBusy=true;statusMessage='';
    try{
      const p=await createProfile(newName.trim());profileList=[...profileList,p];changeProfile(p.id);creating=false;
      statusMessage=message("ui.app.048");
      await tick();importTrigger?.focus();
    }catch{statusMessage=message("ui.app.049");}
    finally{createBusy=false;}
  }
  function changePeriod(p:string) {
    preset=p;offset=0;
    if(p==='all'){from='';to='';}
    if(p==='30'){from=daysBefore(29);to=jstDate();}
    if(p==='90'){from=daysBefore(89);to=jstDate();}
    if(p==='year'){from=jstDate().slice(0,4)+'-01-01';to=jstDate();}
    if(p==='end30'||p==='end90')applyEndPeriod(p);
  }
  function applyEndPeriod(p:string){if(!coverage?.to||!validDate(coverage.to))return;to=coverage.to;from=epochDay(dayEpoch(to)-((p==='end30'?30:90)-1)*DAY);offset=0;}
  function dateChange(){preset='custom';offset=0;}
  function selectList(id:number,row?:Row,trigger?:HTMLElement){
    playlistReturn={offset,search,q,scroll:window.scrollY,listId:id,trigger};
    openedPlaylist=row??displayResult?.rows.find(r=>r.listId===id)??null;listId=id;offset=0;search='';q='';window.scrollTo({top:0,behavior:'instant'});
  }
  function backToLists(){
    const previous=playlistReturn;listId=undefined;offset=previous?.offset??0;search=previous?.search??'';q=previous?.q??'';playlistReturn=null;openedPlaylist=null;
    pendingListReturn=previous?{...previous,profile:profileId,sort:playlistSort}:null;
    if(!previous)window.scrollTo({top:0,behavior:'instant'});
  }
  async function restorePlaylistScroll(id:string,opts:Record<string,unknown>){
    const previous=pendingListReturn;
    if(!previous||previous.profile!==id||view!=='playlists'||listId!==undefined||previous.sort!==opts.sort||previous.offset!==(opts.offset??0)||previous.q!==(opts.q??''))return;
    await tick();if(pendingListReturn!==previous||profileId!==id||view!=='playlists'||listId!==undefined)return;
    pendingListReturn=null;
    const attr=previous.trigger?.dataset.playlistAction!==undefined?'data-playlist-action':'data-playlist-id';
    const trigger=[...document.querySelectorAll<HTMLElement>('['+attr+']')].find(el=>el.getAttribute(attr)===String(previous.listId));
    (trigger??document.getElementById('search'))?.focus({preventScroll:true});window.scrollTo({top:previous.scroll??0,behavior:'instant'});
  }
  async function closePlaylistRestore(){
    const trigger=restoreTrigger;restoreOpen=false;await tick();
    if(trigger?.isConnected)trigger.focus({preventScroll:true});else document.getElementById('main')?.focus({preventScroll:true});
  }
  const openDetail:DetailOpen=(target,row,trigger,range)=>{
    if(!profileId)return;
        const bounded=exactTimeScope(range?.fromAt,range?.toAtExclusive)??exactTimeScope(target.opts.fromAt,target.opts.toAtExclusive);
    const targetFrom=typeof target.opts.from==='string'&&validDate(target.opts.from)?target.opts.from:undefined;
    const targetTo=typeof target.opts.to==='string'&&validDate(target.opts.to)?target.opts.to:undefined;
    detail={profile:profileId,target:{view:target.view,opts:{...target.opts}},name:titleText(row),from:range?.from??targetFrom??(temporal?from:''),to:range?.to??targetTo??(temporal?to:''),media:range?.media??(temporal&&view!=='technical'?media:''),...(bounded??{}),scopeQ:range?.scopeQ??(typeof target.opts.scopeQ==="string"?target.opts.scopeQ:undefined),trigger};
  };
  async function closeDetail(){
    const trigger=detail?.trigger;detail=null;await tick();
    if(trigger?.isConnected)trigger.focus({preventScroll:true});else document.getElementById("main")?.focus({preventScroll:true});
  }
  async function startLimited(kind:'wrapped'|'technical'){
    if(!profileId||busyImport)return;
    picking=true;statusMessage='';job=null;jobId='';
    try{const id=await (kind==='wrapped'?pickAndRefreshWrapped(profileId):pickAndRefreshTechnical(profileId));if(id){jobId=id;await poll(id);}}
    catch{statusMessage=message("ui.app.050");}
    finally{picking=false;}
  }
  async function startImport(){
    if(!profileId||busyImport)return;
    picking=true;statusMessage='';job=null;jobId='';
    try {
      const id=await pickAndImport(profileId);
      if(id){jobId=id;await poll(id);}
    }catch{statusMessage=message("ui.app.051");}
    finally{picking=false;}
  }
  async function poll(id:string){
    if(disposed||id!==jobId)return;
    try{
      const next=await status(id);if(disposed||id!==jobId)return;
      job=next;
      if(next.phase==='running'){pollTimer=setTimeout(()=>void poll(id),350);return;}
      jobId='';cancelling=false;
      if(next.phase==='done'){if(next.result?.kind!=='technical_refresh'&&next.result?.kind!=='wrapped_refresh')clearImageCache(profileId);statusMessage=next.result?.kind==='wrapped_refresh'?message("ui.app.052"):next.result?.kind==='technical_refresh'?message("ui.app.053"):message("ui.app.054");offset=0;refreshId++;}
      else if(next.phase==='cancelled'){statusMessage=message("ui.app.055");refreshId++;}
      else statusMessage=message("ui.app.056");
    }catch{
      if(disposed||id!==jobId)return;
      statusMessage=message("ui.app.057");
      pollTimer=setTimeout(()=>void poll(id),1500);
    }
  }
  async function stopImport(){
    if(!jobId||cancelling)return;
    cancelling=true;
    try{await cancel(jobId);}
    catch{cancelling=false;statusMessage=message("ui.app.058");}
  }
  async function markRow(key:string,value:boolean){
    if(!profileId||pendingMarks.includes(key))return;
    const id=profileId;pendingMarks=[...pendingMarks,key];
    try{
      await mark(id,key,value);
      if(id===profileId&&result)result={...result,rows:result.rows.map(r=>r.uri===key?{...r,marked:value}:r)};
    }catch{statusMessage=message("ui.app.059");}
    finally{pendingMarks=pendingMarks.filter(k=>k!==key);}
  }
  const onError=(message:string)=>{statusMessage=message;};
  function clearHistoryJump(){periodJump=false;historyUri='';historyLabel='';historyOrigin=null;search='';q='';offset=0;}
  async function closeUpdate(){updateOpen=false;await tick();updateTrigger?.focus({preventScroll:true});}
  function periodHistory(range:Period){
    const origin={view,offset,search,q,from,to,preset,media,group,metric,sort,listId,year,historyUri,historyLabel,playlistReturn,scroll:window.scrollY,trigger:document.activeElement instanceof HTMLElement?document.activeElement:undefined};
    navigate('history');historyOrigin=origin;periodJump=true;
    from=range.from;to=range.to;if(range.media!==undefined)media=range.media;preset='custom';historyLabel='period';sort='newest';offset=0;
  }
  function openStudio(range:Period){
    const origin={view,from,to,preset,scroll:window.scrollY,detail,offset,search,q,media,group,metric,sort,listId,year,historyUri,historyLabel,periodJump,historyOrigin,playlistReturn,timeline:timelineBookmark};
    navigate('studio');studioOrigin=origin;studioRange=range;
  }
  async function returnStudio(){
    const source=studioOrigin;if(!source)return;
    navigate(source.view);from=source.from;to=source.to;preset=source.preset;detail=source.detail;
    offset=source.offset;search=source.search;q=source.q;media=source.media;group=source.group;metric=source.metric;sort=source.sort;listId=source.listId;year=source.year;historyUri=source.historyUri;historyLabel=source.historyLabel;periodJump=source.periodJump;historyOrigin=source.historyOrigin;playlistReturn=source.playlistReturn;
    timelineRestore=source.timeline;studioYearRestore=source.year;
    pendingStudioReturn={view:source.view,profile:profileId,scroll:source.scroll};
    await tick();window.scrollTo({top:source.scroll,behavior:'instant'});
    if(!detail)document.getElementById('main')?.focus({preventScroll:true});
  }
  async function restoreStudioScroll(){
    const request=pendingStudioReturn;if(!request||request.view!==view||request.profile!==profileId)return;
    await tick();
    if(request!==pendingStudioReturn||request.view!==view||request.profile!==profileId)return;
    pendingStudioReturn=null;window.scrollTo({top:request.scroll,behavior:'instant'});
  }
  function findLocal(row:Row){
    const origin={view,offset,search,q,from,to,preset,media,group,metric,sort,listId,year,historyUri,historyLabel,playlistReturn,scroll:window.scrollY,trigger:document.activeElement instanceof HTMLElement?document.activeElement:undefined};
    const id=trackId({uri:row.uri}),name=titleText(row);
    navigate('history');historyOrigin=origin;
    from='';to='';preset='all';media='';sort='newest';offset=0;
    historyUri=id?'spotify:track:'+id:'';
    search=id?'':name;q=search;
    historyLabel=name;
    window.scrollTo({top:0,behavior:'instant'});
  }
  async function returnHistory(){
    const previous=historyOrigin;if(!previous)return;
    navigate(previous.view);offset=previous.offset;search=previous.search;q=previous.q;from=previous.from;to=previous.to;preset=previous.preset;media=previous.media;
    group=previous.group;metric=previous.metric;sort=previous.sort;listId=previous.listId;year=previous.year;historyUri=previous.historyUri;historyLabel=previous.historyLabel;playlistReturn=previous.playlistReturn;
    historyOrigin=null;await tick();window.scrollTo({top:previous.scroll??0,behavior:'instant'});if(previous.trigger?.isConnected)previous.trigger.focus({preventScroll:true});
  }
</script>

<svelte:head><title>Listening Atlas Next</title><meta name="description" content={$locale.t("ui.app.062")}/></svelte:head>
<a href="#main" class="skip-link">{$locale.t("ui.app.063")}</a>
<div class="app-shell">
  <Sidebar current={view} onNavigate={navigate}/>
  <div class="workspace">
    <header class="topbar">
      <div class="breadcrumb"><span>{$locale.t("ui.brand.my-atlas")}</span><Icon name="chevron" size={14}/><strong>{meta.label}</strong></div>
      <div class="top-controls">
        <div class="language-control"><label class="sr-only" for="language-select">{$locale.t("ui.language.label")}</label><select id="language-select" title={$locale.t("ui.language.change")} value={$locale.preference} onchange={e=>setLanguage(e.currentTarget.value)}><option value="auto">{$locale.t("ui.language.auto")}</option>{#each languageOptions as option}<option value={option.code} lang={option.code}>{option.label}</option>{/each}</select></div>
        <div class="theme-control" role="group" aria-label={$locale.t("ui.app.064")}>
          {#each themeChoices as choice}
            <button title={choice.label} aria-label={choice.label} aria-pressed={theme===choice.value} class:selected={theme===choice.value} onclick={()=>setTheme(choice.value)}><Icon name={choice.icon} size={17}/></button>
          {/each}
        </div>
        <div class="profile-control">
          <label class="sr-only" for="profile-select">{$locale.t("ui.app.065")}</label>
          <select id="profile-select" aria-label={$locale.t("ui.app.065")} value={profileId} onchange={e=>changeProfile(e.currentTarget.value)} disabled={profilesLoading||busyImport||!profileList.length}>
            {#if !profileList.length}<option value="">{$locale.t("ui.app.066")}</option>{/if}
            {#each profileList as p}<option value={p.id}>{p.name}</option>{/each}
          </select>
          <button bind:this={createTrigger} aria-label={$locale.t("ui.app.067")} title={$locale.t("ui.app.067")} class="icon-button" aria-expanded={creating} disabled={busyImport||profilesLoading} onclick={showCreate}><Icon name="plus" size={19}/></button>
        </div>
        <button bind:this={updateTrigger} class="outline-button safe-update-entry" disabled={!profileId||busyImport} onclick={()=>updateOpen=true}><Icon name="refresh" size={16}/><span>{$locale.t('ui.next.update.open')}</span></button>
        <button bind:this={importTrigger} class="primary-button" disabled={!profileId||busyImport} onclick={startImport}><Icon name="import" size={18}/><span>{picking?$locale.t("ui.app.068"):$locale.t("ui.app.069")}</span></button>
      </div>
    </header>
    <main id="main" tabindex="-1">
      {#if creating}
        <section class="panel create-panel" aria-label={$locale.t("ui.app.070")}>
          <div><h2>{$locale.t("ui.app.067")}</h2><p class="subtle">{$locale.t("ui.app.071")}</p></div>
          <form onsubmit={create}>
            <label for="profile-name" class="sr-only">{$locale.t("ui.app.072")}</label>
            <input id="profile-name" placeholder={$locale.t("ui.app.073")} bind:this={createInput} bind:value={newName} maxlength={64} required onkeydown={e=>{if(e.key==='Escape')void dismissCreate();}}/>
            <button class="primary-button" type="submit" disabled={createBusy||!newName.trim()}>{createBusy?$locale.t("ui.app.074"):$locale.t("ui.app.075")}</button>
            <button type="button" class="outline-button" onclick={dismissCreate}>{$locale.t("ui.app.076")}</button>
          </form>
        </section>
      {/if}
      {#if displayJob || jobRunning}
        <section class="panel job-panel" aria-label={$locale.t("ui.app.077")} aria-live="polite">
          <div class="job-top"><div><span class="eyebrow">{$locale.t("ui.app.078")}</span><h2>{displayJob?.label || $locale.t("ui.app.079")}</h2></div>
            {#if jobRunning}<button class="outline-button" disabled={cancelling} onclick={stopImport}>{cancelling?$locale.t("ui.app.080"):$locale.t("ui.app.081")}</button>
            {:else}<button class="icon-button" aria-label={$locale.t("ui.app.082")} onclick={()=>job=null}><Icon name="close"/></button>{/if}
          </div>
          {#if jobRunning}
            {#if displayJob && displayJob.total>0}<progress max={displayJob.total} value={Math.min(displayJob.done,displayJob.total)} aria-label={$locale.t("ui.app.083")}></progress><p class="subtle">{$locale.read((number(displayJob.done)))} / {$locale.read((number(displayJob.total)))}</p>
            {:else}<progress aria-label={$locale.t("ui.app.083")}></progress>{/if}
          {/if}
          {#if displayJob?.phase==='done'&&displayJob.result}<ImportResultSummary result={displayJob.result}/>{/if}
          {#if displayJob?.phase==='error'}<p class="error-text">{$locale.error(displayJob.errorKey??displayJob.error)||$locale.t("ui.app.084")}</p>{/if}
        </section>
      {/if}
      {#if statusMessage}<div class="notice" role="status"><Icon name="info" size={19}/><span>{$locale.text(statusMessage)}</span><button class="icon-button" aria-label={$locale.t("ui.app.085")} onclick={()=>statusMessage=''}><Icon name="close" size={16}/></button></div>{/if}
      <section class="page-intro">
        <div class="intro-text"><div class="eyebrow page-index"><span class="tiny-diamond"></span> {meta.group.toUpperCase()} / {String(views.findIndex(v=>v.id===view)+1).padStart(2,'0')}</div><h1>{meta.label}</h1><p>{meta.desc}</p></div>
        {#if currentProfile}<span class="profile-badge"><Icon name="shield" size={16}/>{currentProfile.name} {$locale.t("ui.app.086")}</span>{/if}
      </section>
      {#if profilesLoading}
        <div class="panel loading-panel" role="status"><span class="spinner"></span>{$locale.t("ui.app.087")}</div>
      {:else if profileError}
        <div class="panel"><Empty icon="info" title={$locale.t("ui.app.088")} text={$locale.text(profileError)}><button class="outline-button" onclick={loadProfiles}>{$locale.t("ui.app.016")}</button></Empty></div>
      {:else if !profileId}
        <section class="welcome">
          <div class="welcome-copy"><span class="eyebrow">{$locale.t("ui.brand.start")}</span><h2>{$locale.t("ui.app.089")}<br/>{$locale.t("ui.app.090")}</h2><p>{$locale.t("ui.app.091")}</p><button class="primary-button" onclick={showCreate}><Icon name="plus" size={18}/>{$locale.t("ui.app.092")}</button></div>
          <div class="welcome-graphic" aria-hidden="true"><div class="atlas-orbit orbit-a"></div><div class="atlas-orbit orbit-b"></div><div class="atlas-orbit orbit-c"></div><div class="atlas-cross axis-a"></div><div class="atlas-cross axis-b"></div><div class="atlas-center"><Icon name="logo" size={76}/></div><span class="atlas-coordinate c1">{$locale.t("ui.brand.listen")}</span><span class="atlas-coordinate c2">{$locale.t("ui.brand.explore")}</span><span class="atlas-coordinate c3">{$locale.t("ui.brand.return")}</span></div>
        </section>
        <div class="getting-started-grid">
          {#each [['folder','01',$locale.t("ui.app.093"),$locale.t("ui.app.094")],['rank','02',$locale.t("ui.app.095"),$locale.t("ui.app.096")],['discover','03',$locale.t("ui.app.097"),$locale.t("ui.app.098")]] as step}
            <article class="panel step"><span><Icon name={step[0]} size={23}/><span class="eyebrow">{step[1]}</span></span><h3>{step[2]}</h3><p>{step[3]}</p></article>
          {/each}
        </div>
      {:else}
        {#if !['habits','time_machine','retention','mix','studio'].includes(view)}<ArtworkNetworkSettings enabled={onlineEnabled&&prefOwner===profileId} loading={prefLoading} saving={prefSaving} error={$locale.text(prefError)} {retryOff} count={onlineCount} total={onlineTotal} failures={onlineFailures} found={onlineFound} missing={onlineMissing} ambiguous={onlineAmbiguous} deferred={onlineDeferred} pause={networkPause} checkError={$locale.text(pauseCheckError)} wide={widePaused} {resuming} busy={onlineBusy} activePage={onlinePage} onToggle={toggleOnline} onRetry={retryOnlineArtwork} onWide={changeWide}/>{/if}
        {#if view==='studio'}
          {#if studioOrigin}<button class="outline-button studio-return" onclick={returnStudio}><Icon name="left" size={16}/>{$locale.t("ui.app.152")}</button>{/if}
          {#key profileId}<AtlasStudio {profileId} from={studioRange?.from??from} to={studioRange?.to??to} {media} {dark} {refreshId} {onError}/>{/key}
        {:else if view==='time_machine'}
          <!-- Kept mounted below while viewing a linked history period. -->
        {:else if view==='mix'}
          <div class="insight-view">{#key profileId}<MixView {profileId} from="" to="" media="music" {dark} {refreshId} onDetail={openDetail} {onError}/>{/key}</div>
        {:else if view==='wrapped'}
          <YearReview initialYear={studioYearRestore} onStudio={openStudio} {profileId} {refreshId} {busyImport} onRefresh={()=>startLimited('wrapped')} onDetail={openDetail} onYearChange={y=>{year=y;offset=0;void restoreStudioScroll();}} onRawToggle={value=>{wrappedRawOpen=value;offset=0;}} onRawPage={delta=>offset=Math.max(0,offset+delta*displayLimit)} raw={displayResult} rawLoading={loading} rawError={$locale.text(queryError)} {artworks} {onlineItems} {onlineEnabled} {onlineBusy} onArtwork={openArtwork} onFind={findLocal} onRawRetry={()=>refreshId++}/>
        {:else}
        <section class="filter-panel" aria-label={$locale.t("ui.app.099")}>
          {#if temporal}
            <div class="filter-line">
              <div class="filter-group"><span class="filter-label">{view==='technical'?$locale.t("ui.app.100"):$locale.t("ui.app.101")}</span><div class="segmented wrap" role="group" aria-label={$locale.t("ui.app.102")}>
                {#each [['all',$locale.t("ui.app.103")],['30',$locale.t("ui.app.104")],['90',$locale.t("ui.app.105")],['year',$locale.t("ui.app.106")]] as p}<button class:chosen={preset===p[0]} aria-pressed={preset===p[0]} onclick={()=>changePeriod(p[0])} title={p[0]==='30'||p[0]==='90'?$locale.t("ui.app.107")+p[0]+$locale.t("ui.app.108"):p[1]}>{p[1]}</button>{/each}
              </div><span class="subtle">{$locale.t("ui.app.109")}</span></div>
              <div class="filter-group"><span class="filter-label">{$locale.t("ui.app.110")}</span><div class="segmented wrap" role="group" aria-label={$locale.t("ui.app.110")}>{#each [['end30',$locale.t("ui.app.111")],['end90',$locale.t("ui.app.112")]] as p}<button disabled={coverageLoading||!coverage?.to} class:chosen={preset===p[0]} aria-pressed={preset===p[0]} onclick={()=>changePeriod(p[0])}>{p[1]}</button>{/each}</div><span class="subtle">{coverageLoading?$locale.t("ui.app.113"):coverage?.to?$locale.t("ui.app.114")+$locale.date(coverage.to):coverageError?$locale.t("ui.app.115"):$locale.t("ui.app.116")}</span></div>
              <div class="filter-group date-group"><label for="date-from">{$locale.t("ui.app.117")}</label><input id="date-from" type="date" bind:value={from} onchange={dateChange}/><span class="date-tilde">〜</span><label for="date-to" class="sr-only">{$locale.t("ui.app.118")}</label><input id="date-to" type="date" bind:value={to} onchange={dateChange}/></div>
              {#if view!=='technical'&&view!=='retention'}<div class="filter-group"><label for="media">{$locale.t("ui.app.119")}</label><select id="media" bind:value={media} onchange={()=>offset=0}><option value="">{$locale.t("ui.app.120")}</option><option value="music">{$locale.t("ui.app.121")}</option><option value="podcast">{$locale.t("ui.app.122")}</option><option value="audiobook">{$locale.t("ui.app.123")}</option><option value="video">{$locale.t("ui.app.124")}</option><option value="unknown">{$locale.t("ui.app.125")}</option></select></div>{/if}
            </div>
            {#if dateError}<p class="error-text" role="alert">{dateError}</p>{/if}
          {/if}
          {#if view==='rankings'||view==='history'||view==='playlists'||view==='technical'||view==='discovery'||searchable}
            <div class="filter-line">
              {#if view==='rankings'}
                <div class="filter-group"><span class="filter-label">{$locale.t("ui.app.126")}</span><div class="segmented" role="group" aria-label={$locale.t("ui.app.126")}>{#each [['track',$locale.t("ui.app.127")],['artist',$locale.t("ui.app.128")],['album',$locale.t("ui.app.129")]] as p}<button class:chosen={group===p[0]} aria-pressed={group===p[0]} onclick={()=>{group=p[0];offset=0;}}>{p[1]}</button>{/each}</div></div>
                <div class="filter-group"><label for="metric">{$locale.t("ui.app.130")}</label><select id="metric" bind:value={metric} onchange={()=>offset=0}><option value="plays">{$locale.t("ui.app.131")}</option><option value="time">{$locale.t("ui.app.132")}</option><option value="revisits">{$locale.t("ui.app.133")}</option></select></div>
              {:else if view==='history'}
                <div class="filter-group"><label for="sort">{$locale.t("ui.app.134")}</label><select id="sort" bind:value={sort} onchange={()=>offset=0}><option value="newest">{$locale.t("ui.app.135")}</option><option value="oldest">{$locale.t("ui.app.136")}</option><option value="longest">{$locale.t("ui.app.137")}</option></select></div>
              {:else if view==='playlists' && listId!==undefined}
                                <button class="outline-button" onclick={backToLists}><Icon name="left" size={16}/>{$locale.t("ui.app.138")}</button>
              {:else if view==='playlists'}
                <div class="filter-group"><label for="playlist-sort">{$locale.t("ui.playlist.sort")}</label><select id="playlist-sort" bind:value={playlistSort} onchange={()=>offset=0}><option value="id">{$locale.t("ui.playlist.sortId")}</option><option value="name">{$locale.t("ui.playlist.sortName")}</option><option value="items">{$locale.t("ui.playlist.sortItems")}</option></select></div>
              {:else if view==='technical'}
                <div class="filter-group"><span class="filter-label">{$locale.t("ui.app.140")}</span><div class="segmented wrap" role="group" aria-label={$locale.t("ui.app.141")}>{#each techSections as p}<button class:chosen={techSection===p[0]} aria-pressed={techSection===p[0]} onclick={()=>{techSection=p[0];offset=0;}}>{p[1]}</button>{/each}</div></div>
                {#if techSection==='series'}<div class="filter-group"><label for="tech-metric">{$locale.t("ui.app.023")}</label><select id="tech-metric" bind:value={techMetric} onchange={()=>offset=0}>{#each techMetrics as p}<option value={p[0]}>{p[1]}</option>{/each}</select></div>{/if}
                {#if techSection==='series'||techSection==='quality'||techSection==='network'||techSection==='routes'||techSection==='devices'}<div class="filter-group"><label for="tech-grain">{$locale.t("ui.app.142")}</label><select id="tech-grain" bind:value={techGrain} onchange={()=>offset=0}><option value="day">{$locale.t("ui.app.143")}</option><option value="week">{$locale.t("ui.app.144")}</option><option value="month">{$locale.t("ui.app.145")}</option></select></div>{/if}
              {:else if view==='discovery'}
                <div class="filter-group"><span class="filter-label">{$locale.t("ui.app.146")}</span><div class="segmented wrap" role="group" aria-label={$locale.t("ui.app.147")}>{#each discoverySections as p}<button class:chosen={discoverySection===p[0]} aria-pressed={discoverySection===p[0]} onclick={()=>{discoverySection=p[0];offset=0;}}>{p[1]}</button>{/each}</div></div>
              {/if}
              {#if searchable}
                <div class="search-box"><Icon name="search" size={18}/><label class="sr-only" for="search">{$locale.t("ui.app.148")}</label><input id="search" type="search" bind:value={search} placeholder={$locale.t("ui.app.148")} autocomplete="off"/>{#if search}<button class="icon-button" title={$locale.t("ui.app.149")} aria-label={$locale.t("ui.app.149")} onclick={()=>{search='';q='';offset=0;}}><Icon name="close" size={15}/></button>{/if}</div>
              {/if}
            </div>
          {/if}
          {#if view==='history'&&historyLabel}<div class="history-jump" role="status"><span class="chip">{#if periodJump}{$locale.t("ui.next.common.displayRange")}: {$locale.date(from)} — {$locale.date(to)} JST{:else}{historyLabel}{$locale.t(historyUri?"ui.app.060":"ui.app.061")} {$locale.t("ui.app.150")}{/if}</span><button class="text-button compact" onclick={clearHistoryJump}>{$locale.t("ui.app.151")}</button>{#if historyOrigin}<button class="outline-button compact" onclick={returnHistory}><Icon name="left" size={15}/>{$locale.t("ui.app.152")}</button>{/if}</div>{/if}
        </section>
        {#if view==='technical'}<div class="tech-refresh-note"><span><Icon name="info" size={16}/> {$locale.t("ui.app.153")}</span><button class="outline-button compact" disabled={busyImport} onclick={()=>startLimited('technical')}><Icon name="refresh" size={15}/>{$locale.t("ui.app.154")}</button></div>{/if}
        {#if dateError && temporal}
          <div class="panel"><Empty icon="info" title={$locale.t("ui.app.155")} text={dateError}/></div>
        {:else if view==='overview'}
          <TimelineExplorer initialBookmark={timelineRestore} onBookmark={value=>{timelineBookmark=value;if(value)void restoreStudioScroll();}} onStudio={openStudio} {profileId} {from} {to} {media} {dark} {refreshId} onDetail={openDetail} onDiscovery={()=>navigate('discovery')}/>
        {:else if view==='habits'}
          <!-- Kept mounted below while viewing a linked history period. -->
        {:else if view==='retention'}
          <div class="insight-view">{#key profileId}<RetentionView {profileId} {from} {to} {media} {dark} {refreshId} onDetail={openDetail} {onError}/>{/key}</div>
        {:else if loading&&!(view==='technical'&&displayResult)}
          <div class="panel loading-panel" role="status"><span class="spinner"></span>{$locale.t("ui.app.156")}</div>
        {:else if queryError&&!(view==='technical'&&displayResult)}
          <div class="panel"><Empty icon="info" title={$locale.t("ui.app.157")} text={$locale.text(queryError)}><button class="outline-button" onclick={()=>refreshId++}><Icon name="refresh" size={17}/>{$locale.t("ui.app.016")}</button></Empty></div>
        {:else if displayResult}
          {#if loading}<div class="timeline-loading" role="status"><span class="spinner"></span>{$locale.t("ui.app.158")}</div>{/if}
          {#if queryError}<div class="notice" role="alert"><Icon name="info" size={16}/><span>{$locale.text(queryError)} {$locale.t("ui.app.159")}</span><button class="outline-button compact" onclick={()=>refreshId++}>{$locale.t("ui.app.016")}</button></div>{/if}
                    {#if view==='playlists'&&listId===undefined&&resultOwner===profileId&&displayResult.restoreAvailable===true}
            <section class="panel playlist-restore-banner" aria-label={$locale.t('ui.playlist.restoreOpen')}><div><Icon name="info" size={19}/><p>{$locale.t('ui.playlist.restoreBanner')}</p></div><button class="outline-button" bind:this={restoreTrigger} disabled={busyImport} onclick={()=>restoreOpen=true}><Icon name="refresh" size={16}/>{$locale.t('ui.playlist.restoreOpen')}</button></section>
          {/if}
          {#if view==='playlists'&&listId!==undefined}
            <section class="panel playlist-detail-header"><div class="playlist-heading"><span class="eyebrow">{$locale.t('ui.playlist.localId',{id:listId})}</span><h2 class="playlist-detail-name">{activePlaylistName}</h2>{#if playlistStatus(activePlaylist??undefined,$locale)}<p class="subtle">{playlistStatus(activePlaylist??undefined,$locale)}</p>{/if}{#if typeof activePlaylist?.items==='number'}<span class="count-pill">{$locale.t('ui.playlist.totalItems',{count:activePlaylist.items})}</span>{/if}</div>
            <p class="subtle playlist-uri">{#if typeof activePlaylist?.uri==='string'&&/^spotify:playlist:[A-Za-z0-9]{22}$/.test(activePlaylist.uri)}{$locale.t('ui.playlist.sourceUri')}: <code>{activePlaylist.uri}</code>{:else}{$locale.t('ui.playlist.noUri')}{/if}</p></section>
          {/if}
          <Stats items={displayResult.summary || []}/>
          {#if displayResult.note}<div class="data-note"><Icon name="info" size={17}/><p>{displayResult.note}</p></div>{/if}
          {#if view==='technical'&&displayResult.charts?.length}<TechnicalCharts charts={displayResult.charts} {dark}/>{/if}
                    {#if displayResult.rows.length===0&&view==='playlists'&&(listId!==undefined||q)}
            <section class="panel playlist-empty"><Empty icon="list" title={listId!==undefined&&displayResult.playlist===null?$locale.t("ui.playlist.notFound"):listId!==undefined&&activePlaylist?.items===0?$locale.t("ui.playlist.emptyTitle"):$locale.t("ui.app.160")} text={listId!==undefined&&displayResult.playlist===null?$locale.t("ui.playlist.notFound"):listId!==undefined&&activePlaylist?.items===0?$locale.t("ui.playlist.emptyText"):$locale.t("ui.playlist.noMatch")}>{#if q}<button class="outline-button" onclick={()=>{search='';q='';offset=0;}}>{$locale.t('ui.app.149')}</button>{/if}</Empty></section>
          {:else if displayResult.rows.length===0}
            <section class="panel"><Empty icon="folder" title={$locale.t("ui.app.160")} text={$locale.t("ui.app.161")}><button class="outline-button" disabled={busyImport} onclick={startImport}><Icon name="import" size={17}/>{$locale.t("ui.app.069")}</button></Empty></section>
          {:else}
            <section class:panel={!isCards} class="results-section" aria-label={$locale.t("ui.app.162")}>
              <div class="results-head"><div><span class="eyebrow">{isCards?$locale.t("ui.app.163"):$locale.t("ui.app.164")}</span><h2>{isCards?$locale.t("ui.app.165"):hasChart?$locale.t("ui.app.166"):view==='playlists'&&listId!==undefined?$locale.t("ui.app.167"):meta.label+$locale.t("ui.app.168")}</h2></div><span class="count-pill">{$locale.read((number(displayResult.total)))} {$locale.t("ui.app.169")}</span></div>
              {#if displayResult.total>displayLimit}<div class="pagination pagination-top" aria-label={$locale.t("ui.app.170")}><span>{$locale.read((number(displayResult.offset+1)))}–{$locale.read((number(Math.min(displayResult.offset+displayResult.rows.length,displayResult.total))))} / {$locale.read((number(displayResult.total)))} {$locale.t("ui.app.169")}</span><div><button class="outline-button compact" aria-label={$locale.t("ui.app.171")} disabled={loading||displayResult.offset===0} onclick={()=>offset=Math.max(0,(displayResult?.offset??0)-displayLimit)}><Icon name="left" size={16}/>{$locale.t("ui.app.172")}</button><button class="outline-button compact" aria-label={$locale.t("ui.app.173")} disabled={loading||displayResult.offset+displayResult.rows.length>=displayResult.total} onclick={()=>offset=(displayResult?.offset??0)+displayLimit}>{$locale.t("ui.app.174")}<Icon name="chevron" size={16}/></button></div></div>{/if}
              {#if artworkError}<div class="notice" role="status"><Icon name="info" size={17}/><span>{$locale.text(artworkError)}</span><button class="outline-button compact" onclick={()=>artworkEpoch++}>{$locale.t("ui.app.175")}</button></div>{/if}
              {#if isCards}<DiscoveryCards onDetail={openDetail} rows={displayResult.rows} pending={pendingMarks} onMark={markRow} {onError} onFind={findLocal} {artworks} {onlineItems} {onlineEnabled} {onlineBusy} onArtwork={openArtwork}/>
              {:else}<DataTable onDetail={view==='rankings'||view==='history'||view==='library'||(view==='playlists'&&listId!==undefined)?openDetail:undefined} rows={displayResult.rows} columns={displayResult.columns} tracks={canTrack} {showArtwork} {artworks} {onlineItems} {onlineEnabled} {onlineBusy} onArtwork={openArtwork} {onError} onFind={findLocal} selectList={view==='playlists'&&listId===undefined?selectList:undefined}/>{/if}
              {#if displayResult.total>0}
                <div class="pagination" aria-label={$locale.t("ui.app.176")}><span>{$locale.read((number(displayResult.offset+1)))}–{$locale.read((number(Math.min(displayResult.offset+displayResult.rows.length,displayResult.total))))} / {$locale.read((number(displayResult.total)))} {$locale.t("ui.app.169")}</span><div><button class="outline-button compact" disabled={loading||displayResult.offset===0} onclick={()=>offset=Math.max(0,(displayResult?.offset??0)-displayLimit)}><Icon name="left" size={16}/>{$locale.t("ui.app.172")}</button><button class="outline-button compact" disabled={loading||displayResult.offset+displayResult.rows.length>=displayResult.total} onclick={()=>offset=(displayResult?.offset??0)+displayLimit}>{$locale.t("ui.app.174")}<Icon name="chevron" size={16}/></button></div></div>
              {/if}
            </section>
          {/if}
        {/if}
        {/if}
      {/if}
      {#if profileId&&!dateError&&(view==='habits'||(view==='history'&&historyOrigin?.view==='habits'))}
        <div class="insight-view" hidden={view!=='habits'}>{#key profileId}<HabitsView {profileId} from={view==='habits'?from:historyOrigin?.from??''} to={view==='habits'?to:historyOrigin?.to??''} media={view==='habits'?media:historyOrigin?.media??''} {dark} {refreshId} onPeriod={periodHistory} onDetail={openDetail} {onError}/>{/key}</div>
      {/if}
      {#if profileId&&(view==='time_machine'||(view==='history'&&historyOrigin?.view==='time_machine'))}
        <div class="insight-view" hidden={view!=='time_machine'}>{#key profileId}<TimeMachineView {profileId} from={view==='time_machine'?from:historyOrigin?.from??''} to={view==='time_machine'?to:historyOrigin?.to??''} media={view==='time_machine'?media:historyOrigin?.media??''} {dark} {refreshId} onPeriod={periodHistory} onDetail={openDetail} {onError}/>{/key}</div>
      {/if}
      {#if restoreOpen}<PlaylistRestoreDialog {profileId} profileName={currentProfile?.name??""} onClose={closePlaylistRestore} onCommitted={()=>{refreshId++;statusMessage="ui.playlist.done";}}/>{/if}
      {#if updateOpen}<HistoryUpdateDialog {profileId} profileName={currentProfile?.name??""} onClose={closeUpdate} onCommitted={()=>{refreshId++;offset=0;artworkEpoch++;}}/>{/if}
      {#if detail}<DetailDialog onStudio={openStudio} profileId={detail.profile} initial={detail.target} initialName={detail.name} from={detail.from} to={detail.to} media={detail.media} fromAt={detail.fromAt} toAtExclusive={detail.toAtExclusive} scopeQ={detail.scopeQ} {dark} onClose={closeDetail}/>{/if}
      {#if artDialog}<ArtworkDialog profileId={artDialog.profile} title={artDialog.title} identity={artDialog.key} displayLocal={artworks[artworkToken(artDialog.key)]} displayOnline={onlineItemFor(artDialog.key,onlineItems)} {onlineEnabled} {onlineBusy} {onError} onClose={closeArtwork} onUpdated={()=>artworkEpoch++}/>{/if}
      <footer class="workspace-footer"><span>LISTENING ATLAS NEXT</span><span>{$locale.t("ui.app.177")}</span></footer>
    </main>
  </div>
</div>
