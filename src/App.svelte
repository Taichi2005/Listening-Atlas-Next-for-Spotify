<script lang="ts">
  import { onMount, tick, untrack } from 'svelte';
  import { profiles, createProfile, pickAndImport, pickAndRefreshWrapped, pickAndRefreshTechnical, status, cancel, query, mark, artworkLookup, onlineArtworkEnabled, setOnlineArtwork, onlineArtworkLookup, cancelOnlineArtwork, onlineArtworkPause, onlineArtworkResume, onlineArtworkCached, type OnlineArtworkPause, type OnlineArtworkItem, type ArtworkKey, type Profile, type Job } from './lib/bridge';
  import { views, type View, type Result, type Theme, type Row, validDate, daysBefore, jstDate, number, titleText, trackId } from './lib/model';
  import Icon from './lib/Icon.svelte';
  import Sidebar from './lib/Sidebar.svelte';
  import Empty from './lib/Empty.svelte';
  import Stats from './lib/Stats.svelte';
  import DataTable from './lib/DataTable.svelte';
  import TimelineExplorer from './lib/TimelineExplorer.svelte';
  import DetailDialog from './lib/DetailDialog.svelte';
  import YearReview from './lib/YearReview.svelte';
  import {type DetailTarget,type DetailOpen} from './lib/detail';
  import TechnicalCharts from './lib/TechnicalCharts.svelte';
  import ImportResultSummary from './lib/ImportResultSummary.svelte';
  import {dayEpoch,epochDay,DAY} from './lib/timeline';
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
  let view = $state<View>('overview');
  let result = $state<Result | null>(null);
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
    playlistReturn:{offset:number;search:string;q:string}|null;
  }|null>(null);
  let playlistReturn=$state<{offset:number;search:string;q:string}|null>(null);
  let media = $state('');
  let group = $state('track');
  let metric = $state('plays');
  let sort = $state('newest');
  let year = $state('');
  let wrappedRawOpen=$state(false);
  let detail=$state<{profile:string;target:DetailTarget;name:string;from:string;to:string;media:string;trigger:HTMLElement}|null>(null);
  let wrappedYears = $state<number[]>([]);
  let listId = $state<number | undefined>(undefined);
  let techSection = $state('metrics');
  let techMetric = $state('bitrate_bps');
  let techGrain = $state('week');
  let discoverySection = $state('new');
  let job = $state<Job | null>(null);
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
  let meta = $derived(views.find(v=>v.id===view)!);
  let temporal = $derived(['overview','rankings','history','technical'].includes(view));
  let searchable = $derived(['rankings','history','library','playlists'].includes(view));
  let dateError = $derived(!validDate(from)||!validDate(to)||(from&&to&&from>to) ? '開始日と終了日を正しく入力してください。' : '');
  let currentProfile = $derived(profileList.find(p=>p.id===profileId));
  let jobRunning = $derived(Boolean(jobId && (!job || job.phase==='running')));
  let busyImport = $derived(picking||jobRunning);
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

  const techMetrics = [
    ['bitrate_bps','選択ファイルのビットレート'],
    ['target_bitrate_bps','選択目標ビットレート'],
    ['wifi_bps','Wi-Fi 希望ビットレート'],
    ['cellular_bps','モバイル回線 希望ビットレート'],
    ['selected_wifi_bps','選択 Wi-Fi 設定'],
    ['selected_cellular_bps','選択モバイル回線設定'],
    ['cdn_bytes','CDN取得量'],['cache_bytes','キャッシュ取得量'],['ap_bytes','AP取得量'],
    ['transfer_ms','転送時間'],['resolve_ms','名前解決時間'],['stutter','途切れ'],['playback_error','再生エラー'],['fatal','重大エラー'],['retry','再試行'],['wifi_bytes','Wi-Fi取得量'],['carrier_bytes','モバイル取得量'],['ethernet_bytes','有線取得量'],['unknown_bytes','不明回線取得量'],['download_ms','ダウンロード時間'],['cdn_resolve_ms','CDN名前解決時間']
  ];
  const techSections=[['metrics','指標'],['series','時間推移'],['network','回線'],['routes','出力経路'],['devices','デバイス'],['quality','遅延・エラー']];
  const discoverySections=[['new','未記録候補'],['unlabelled','曲名なし'],['rediscovery','再発掘'],['unverified','照合保留'],['evaluation','評価の目安']];
  const themeChoices: {value: Theme;icon: string;label: string}[] = [
    {value:'system',icon:'system',label:'システムに合わせる'},
    {value:'light',icon:'sun',label:'ライト'},
    {value:'dark',icon:'moon',label:'ダーク'}
  ];

  function setTheme(t:Theme) {
    theme=t; try{localStorage.setItem('atlas-next-theme',t);}catch{}
  }
  async function loadProfiles() {
    profilesLoading=true;profileError='';
    try{
      profileList=await profiles();
      if(!profileList.some(p=>p.id===profileId)) profileId=profileList[0]?.id??'';
    }catch{profileError='プロファイル一覧を取得できません。再試行してください。';}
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
    if(!id||v==='overview'||(v==='wrapped'&&!wrappedRawOpen)){requestSeq++;result=null;loading=false;queryError='';return;}
    const opts:Record<string,unknown>={offset,limit:displayLimit};
    if(temporal){
      if(dateError){requestSeq++;result=null;loading=false;queryError='';return;}
      if(from)opts.from=from;if(to)opts.to=to;if(media&&v!=='technical')opts.media=media;
    }
    if(searchable&&q)opts.q=q;
    if(v==='rankings'){opts.group=group;opts.metric=metric;}
    if(v==='history'){opts.sort=sort;if(historyUri)opts.uri=historyUri;}
    if(v==='wrapped'&&year)opts.year=Number(year);
    if(v==='playlists'&&listId!==undefined)opts.listId=listId;
    if(v==='technical'){opts.section=techSection;opts.grain=techGrain;if(techSection==='series')opts.metric=techMetric;}
    if(v==='discovery')opts.section=discoverySection;
    untrack(()=>{void refresh(id,v,opts,version);});
  });
  $effect(()=>{
    const id=profileId,scope=coverageScope,kind=scope==='listening'?media:'',revision=refreshId;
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
    }catch{if(!disposed&&seq===artRequest)artworkError='保存画像を読み込めませんでした。画像の再読み込みをお試しください。';}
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
      if(seq===prefRequest&&!disposed){prefOwner=id;prefError='オンライン設定を確認できませんでした。通信は行いません。';}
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
        prefError=enabled?'オンライン設定を保存できませんでした。画像の通信は行いません。':'画像表示は停止しましたが、オフ設定の保存に失敗しました。再保存してください。';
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
        pauseCheckError='取得済み画像を確認できませんでした。オンライン照会は停止しています。';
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
        pauseCheckError='再試行の許可を確認できませんでした。オンライン照会は行いません。';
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
        pauseCheckError='取得の停止状態を確認できませんでした。未照会として停止しました。';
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
          pauseCheckError='取得結果を確認できませんでした。未確認の作品を未照会として停止しました。';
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
          pauseCheckError='照合が中断されたため、残りは未照会として停止しました。';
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
      shownQuery={id,view:v,signature};resultOwner=id;result=response as Result;
      if(v==='wrapped' && Array.isArray(response.years))wrappedYears=response.years;
      if(response.total>0 && opts.offset && response.rows.length===0){offset=0;}
    }catch{if(seq===requestSeq&&!disposed)queryError='集計できませんでした。データまたは条件を確認して再試行してください。';}
    finally{if(seq===requestSeq&&!disposed)loading=false;}
  }
  function navigate(next:View){
    if(next===view)return;
    detail=null;wrappedRawOpen=false;
    if(view==='technical'||next==='technical'){
      if(view==='technical'){technicalPeriod={from,to,preset};({from,to,preset}=listeningPeriod);}
      else{listeningPeriod={from,to,preset};({from,to,preset}=technicalPeriod);}
    }
    historyUri='';historyLabel='';historyOrigin=null;playlistReturn=null;
    window.scrollTo({top:0,left:0,behavior:'instant'});
    artRequest++;artworks={};manualReady=false;clearOnlineView();retryGranted=null;artDialog=null;
    view=next;offset=0;search='';q='';listId=undefined;statusMessage='';
  }
  function changeProfile(id:string){
    if(busyImport||id===profileId)return;
    detail=null;wrappedRawOpen=false;
    artRequest++;artworks={};manualReady=false;clearOnlineView();clearImageCache(id);widePaused=false;resultOwner='';artDialog=null;
    prefRequest++;prefOwner='';onlineEnabled=false;prefLoading=true;prefSaving=false;
    historyUri='';historyLabel='';historyOrigin=null;playlistReturn=null;
    from='';to='';preset='all';media='';listeningPeriod={from:'',to:'',preset:'all'};technicalPeriod={from:'',to:'',preset:'all'};
    profileId=id;offset=0;search='';q='';listId=undefined;year='';wrappedYears=[];statusMessage='';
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
      statusMessage='プロファイルを作成しました。ZIPを取り込んでください。';
      await tick();importTrigger?.focus();
    }catch{statusMessage='プロファイルを作成できませんでした。別の名前を試してください。';}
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
  function selectList(id:number){playlistReturn={offset,search,q};listId=id;offset=0;search='';q='';window.scrollTo({top:0,behavior:'instant'});}
  function backToLists(){const previous=playlistReturn;listId=undefined;offset=previous?.offset??0;search=previous?.search??'';q=previous?.q??'';playlistReturn=null;window.scrollTo({top:0,behavior:'instant'});}
  const openDetail:DetailOpen=(target,row,trigger,range)=>{
    if(!profileId)return;
    detail={profile:profileId,target:{view:target.view,opts:{...target.opts}},name:titleText(row),from:range?.from??(temporal?from:''),to:range?.to??(temporal?to:''),media:temporal&&view!=='technical'?media:'',trigger};
  };
  async function closeDetail(){
    const trigger=detail?.trigger;detail=null;await tick();
    if(trigger?.isConnected)trigger.focus({preventScroll:true});
  }
  async function startLimited(kind:'wrapped'|'technical'){
    if(!profileId||busyImport)return;
    picking=true;statusMessage='';job=null;jobId='';
    try{const id=await (kind==='wrapped'?pickAndRefreshWrapped(profileId):pickAndRefreshTechnical(profileId));if(id){jobId=id;await poll(id);}}
    catch{statusMessage='対象データの選択または更新を開始できませんでした。';}
    finally{picking=false;}
  }
  async function startImport(){
    if(!profileId||busyImport)return;
    picking=true;statusMessage='';job=null;jobId='';
    try {
      const id=await pickAndImport(profileId);
      if(id){jobId=id;await poll(id);}
    }catch{statusMessage='ZIPの選択または取り込みを開始できませんでした。';}
    finally{picking=false;}
  }
  async function poll(id:string){
    if(disposed||id!==jobId)return;
    try{
      const next=await status(id);if(disposed||id!==jobId)return;
      job=next;
      if(next.phase==='running'){pollTimer=setTimeout(()=>void poll(id),350);return;}
      jobId='';cancelling=false;
      if(next.phase==='done'){if(next.result?.kind!=='technical_refresh'&&next.result?.kind!=='wrapped_refresh')clearImageCache(profileId);statusMessage=next.result?.kind==='wrapped_refresh'?'公式Wrappedを更新しました。':next.result?.kind==='technical_refresh'?'技術指標の限定更新が完了しました。':'取り込みが完了しました。集計を更新しました。';offset=0;refreshId++;}
      else if(next.phase==='cancelled'){statusMessage='取り込みを取り消しました。既存データは変更されていません。';refreshId++;}
      else statusMessage='取り込みに失敗しました。詳細を確認してから再試行してください。';
    }catch{
      if(disposed||id!==jobId)return;
      statusMessage='進捗を確認できません。取り込み状況を再確認しています。';
      pollTimer=setTimeout(()=>void poll(id),1500);
    }
  }
  async function stopImport(){
    if(!jobId||cancelling)return;
    cancelling=true;
    try{await cancel(jobId);}
    catch{cancelling=false;statusMessage='取り消しを要求できませんでした。再試行してください。';}
  }
  async function markRow(key:string,value:boolean){
    if(!profileId||pendingMarks.includes(key))return;
    const id=profileId;pendingMarks=[...pendingMarks,key];
    try{
      await mark(id,key,value);
      if(id===profileId&&result)result={...result,rows:result.rows.map(r=>r.uri===key?{...r,marked:value}:r)};
    }catch{statusMessage='印を保存できませんでした。';}
    finally{pendingMarks=pendingMarks.filter(k=>k!==key);}
  }
  const onError=(message:string)=>{statusMessage=message;};
  function clearHistoryJump(){historyUri='';historyLabel='';historyOrigin=null;search='';q='';offset=0;}
  function findLocal(row:Row){
    const origin={view,offset,search,q,from,to,preset,media,group,metric,sort,listId,year,historyUri,historyLabel,playlistReturn};
    const id=trackId({uri:row.uri}),name=titleText(row);
    navigate('history');historyOrigin=origin;
    from='';to='';preset='all';media='';sort='newest';offset=0;
    historyUri=id?'spotify:track:'+id:'';
    search=id?'':name;q=search;
    historyLabel=id?name+'（曲ID完全一致）':name+'（名称検索・同名別曲を含む）';
    window.scrollTo({top:0,behavior:'instant'});
  }
  function returnHistory(){
    const previous=historyOrigin;if(!previous)return;
    navigate(previous.view);offset=previous.offset;search=previous.search;q=previous.q;from=previous.from;to=previous.to;preset=previous.preset;media=previous.media;
    group=previous.group;metric=previous.metric;sort=previous.sort;listId=previous.listId;year=previous.year;historyUri=previous.historyUri;historyLabel=previous.historyLabel;playlistReturn=previous.playlistReturn;
    historyOrigin=null;window.scrollTo({top:0,behavior:'instant'});
  }
</script>

<svelte:head><title>Listening Atlas Next</title><meta name="description" content="ローカルの聴取記録を見渡す音楽分析アプリ"/></svelte:head>
<a href="#main" class="skip-link">メインへ移動</a>
<div class="app-shell">
  <Sidebar current={view} onNavigate={navigate}/>
  <div class="workspace">
    <header class="topbar">
      <div class="breadcrumb"><span>MY ATLAS</span><Icon name="chevron" size={14}/><strong>{meta.label}</strong></div>
      <div class="top-controls">
        <div class="theme-control" role="group" aria-label="外観">
          {#each themeChoices as choice}
            <button title={choice.label} aria-label={choice.label} aria-pressed={theme===choice.value} class:selected={theme===choice.value} onclick={()=>setTheme(choice.value)}><Icon name={choice.icon} size={17}/></button>
          {/each}
        </div>
        <div class="profile-control">
          <label class="sr-only" for="profile-select">プロファイル</label>
          <select id="profile-select" aria-label="プロファイル" value={profileId} onchange={e=>changeProfile(e.currentTarget.value)} disabled={profilesLoading||busyImport||!profileList.length}>
            {#if !profileList.length}<option value="">プロファイルなし</option>{/if}
            {#each profileList as p}<option value={p.id}>{p.name}</option>{/each}
          </select>
          <button bind:this={createTrigger} aria-label="新しいプロファイル" title="新しいプロファイル" class="icon-button" aria-expanded={creating} disabled={busyImport||profilesLoading} onclick={showCreate}><Icon name="plus" size={19}/></button>
        </div>
        <button bind:this={importTrigger} class="primary-button" disabled={!profileId||busyImport} onclick={startImport}><Icon name="import" size={18}/><span>{picking?'選択中…':'ZIPを取り込む'}</span></button>
      </div>
    </header>
    <main id="main" tabindex="-1">
      {#if creating}
        <section class="panel create-panel" aria-label="プロファイルの作成">
          <div><h2>新しいプロファイル</h2><p class="subtle">履歴と分析データを分けて管理できます。</p></div>
          <form onsubmit={create}>
            <label for="profile-name" class="sr-only">プロファイル名</label>
            <input id="profile-name" placeholder="例：マイアーカイブ" bind:this={createInput} bind:value={newName} maxlength={64} required onkeydown={e=>{if(e.key==='Escape')void dismissCreate();}}/>
            <button class="primary-button" type="submit" disabled={createBusy||!newName.trim()}>{createBusy?'作成中…':'作成'}</button>
            <button type="button" class="outline-button" onclick={dismissCreate}>閉じる</button>
          </form>
        </section>
      {/if}
      {#if job || jobRunning}
        <section class="panel job-panel" aria-label="取り込み状況" aria-live="polite">
          <div class="job-top"><div><span class="eyebrow">IMPORT / 取り込み</span><h2>{job?.label || '準備中…'}</h2></div>
            {#if jobRunning}<button class="outline-button" disabled={cancelling} onclick={stopImport}>{cancelling?'取り消し中…':'取り消す'}</button>
            {:else}<button class="icon-button" aria-label="取り込み通知を閉じる" onclick={()=>job=null}><Icon name="close"/></button>{/if}
          </div>
          {#if jobRunning}
            {#if job && job.total>0}<progress max={job.total} value={Math.min(job.done,job.total)} aria-label="取り込み進捗"></progress><p class="subtle">{number(job.done)} / {number(job.total)}</p>
            {:else}<progress aria-label="取り込み進捗"></progress>{/if}
          {/if}
          {#if job?.phase==='done'&&job.result}<ImportResultSummary result={job.result}/>{/if}
          {#if job?.phase==='error'}<p class="error-text">{job.error||'取り込みに失敗しました。'}</p>{/if}
        </section>
      {/if}
      {#if statusMessage}<div class="notice" role="status"><Icon name="info" size={19}/><span>{statusMessage}</span><button class="icon-button" aria-label="通知を閉じる" onclick={()=>statusMessage=''}><Icon name="close" size={16}/></button></div>{/if}
      <section class="page-intro">
        <div class="intro-text"><div class="eyebrow page-index"><span class="tiny-diamond"></span> {meta.group.toUpperCase()} / 0{views.findIndex(v=>v.id===view)+1}</div><h1>{meta.label}</h1><p>{meta.desc}</p></div>
        {#if currentProfile}<span class="profile-badge"><Icon name="shield" size={16}/>{currentProfile.name} · ローカル</span>{/if}
      </section>
      {#if profilesLoading}
        <div class="panel loading-panel" role="status"><span class="spinner"></span>プロファイルを読み込んでいます…</div>
      {:else if profileError}
        <div class="panel"><Empty icon="info" title="読み込めませんでした" text={profileError}><button class="outline-button" onclick={loadProfiles}>再試行</button></Empty></div>
      {:else if !profileId}
        <section class="welcome">
          <div class="welcome-copy"><span class="eyebrow">START YOUR ATLAS</span><h2>聴いた音楽を、<br/>自分の地図に。</h2><p>Spotify のエクスポート ZIP を取り込むだけ。集計・履歴・振り返りを、あなたのコンピューターの中で確認できます。</p><button class="primary-button" onclick={showCreate}><Icon name="plus" size={18}/>プロファイルを作成</button></div>
          <div class="welcome-graphic" aria-hidden="true"><div class="atlas-orbit orbit-a"></div><div class="atlas-orbit orbit-b"></div><div class="atlas-orbit orbit-c"></div><div class="atlas-cross axis-a"></div><div class="atlas-cross axis-b"></div><div class="atlas-center"><Icon name="logo" size={76}/></div><span class="atlas-coordinate c1">01 / LISTEN</span><span class="atlas-coordinate c2">02 / EXPLORE</span><span class="atlas-coordinate c3">03 / RETURN</span></div>
        </section>
        <div class="getting-started-grid">
          {#each [['folder','01','データを取り込む','SpotifyからダウンロードしたZIPを選択'],['rank','02','傾向を知る','月別時間・順位・技術データを確認'],['discover','03','音楽を発掘','候補に印を付け、公式Webページへ']] as step}
            <article class="panel step"><span><Icon name={step[0]} size={23}/><span class="eyebrow">{step[1]}</span></span><h3>{step[2]}</h3><p>{step[3]}</p></article>
          {/each}
        </div>
      {:else}
        <ArtworkNetworkSettings enabled={onlineEnabled&&prefOwner===profileId} loading={prefLoading} saving={prefSaving} error={prefError} {retryOff} count={onlineCount} total={onlineTotal} failures={onlineFailures} found={onlineFound} missing={onlineMissing} ambiguous={onlineAmbiguous} deferred={onlineDeferred} pause={networkPause} checkError={pauseCheckError} wide={widePaused} {resuming} busy={onlineBusy} activePage={onlinePage} onToggle={toggleOnline} onRetry={retryOnlineArtwork} onWide={changeWide}/>
        {#if view==='wrapped'}
          <YearReview {profileId} {refreshId} {busyImport} onRefresh={()=>startLimited('wrapped')} onDetail={openDetail} onYearChange={y=>{year=y;offset=0;}} onRawToggle={value=>{wrappedRawOpen=value;offset=0;}} onRawPage={delta=>offset=Math.max(0,offset+delta*displayLimit)} raw={result} rawLoading={loading} rawError={queryError} {artworks} {onlineItems} {onlineEnabled} {onlineBusy} onArtwork={openArtwork} onFind={findLocal} onRawRetry={()=>refreshId++}/>
        {:else}
        <section class="filter-panel" aria-label="表示条件">
          {#if temporal}
            <div class="filter-line">
              <div class="filter-group"><span class="filter-label">{view==='technical'?'技術期間（JST）':'聴取期間（JST）'}</span><div class="segmented wrap" role="group" aria-label="期間">
                {#each [['all','全期間'],['30','30日'],['90','90日'],['year','今年']] as p}<button class:chosen={preset===p[0]} aria-pressed={preset===p[0]} onclick={()=>changePeriod(p[0])} title={p[0]==='30'||p[0]==='90'?'今日を含む過去'+p[0]+'日':p[1]}>{p[1]}</button>{/each}
              </div><span class="subtle">30日・90日＝今日基準</span></div>
              <div class="filter-group"><span class="filter-label">記録末尾基準</span><div class="segmented wrap" role="group" aria-label="記録末尾基準">{#each [['end30','末尾30日'],['end90','末尾90日']] as p}<button disabled={coverageLoading||!coverage?.to} class:chosen={preset===p[0]} aria-pressed={preset===p[0]} onclick={()=>changePeriod(p[0])}>{p[1]}</button>{/each}</div><span class="subtle">{coverageLoading?'確認中…':coverage?.to?'最終記録 '+coverage.to:coverageError?'確認できません':'記録なし'}</span></div>
              <div class="filter-group date-group"><label for="date-from">開始日</label><input id="date-from" type="date" bind:value={from} onchange={dateChange}/><span class="date-tilde">〜</span><label for="date-to" class="sr-only">終了日</label><input id="date-to" type="date" bind:value={to} onchange={dateChange}/></div>
              {#if view!=='technical'}<div class="filter-group"><label for="media">種別</label><select id="media" bind:value={media} onchange={()=>offset=0}><option value="">すべて</option><option value="music">音楽</option><option value="podcast">ポッドキャスト</option><option value="audiobook">オーディオブック</option><option value="video">動画</option><option value="unknown">不明</option></select></div>{/if}
            </div>
            {#if dateError}<p class="error-text" role="alert">{dateError}</p>{/if}
          {/if}
          {#if view==='rankings'||view==='history'||view==='playlists'||view==='technical'||view==='discovery'||searchable}
            <div class="filter-line">
              {#if view==='rankings'}
                <div class="filter-group"><span class="filter-label">集計単位</span><div class="segmented" role="group" aria-label="集計単位">{#each [['track','曲'],['artist','アーティスト'],['album','アルバム']] as p}<button class:chosen={group===p[0]} aria-pressed={group===p[0]} onclick={()=>{group=p[0];offset=0;}}>{p[1]}</button>{/each}</div></div>
                <div class="filter-group"><label for="metric">順位の基準</label><select id="metric" bind:value={metric} onchange={()=>offset=0}><option value="plays">再生回数</option><option value="time">再生時間</option><option value="revisits">再訪日数</option></select></div>
              {:else if view==='history'}
                <div class="filter-group"><label for="sort">並び順</label><select id="sort" bind:value={sort} onchange={()=>offset=0}><option value="newest">新しい順</option><option value="oldest">古い順</option><option value="longest">再生時間順</option></select></div>
              {:else if view==='playlists' && listId!==undefined}
                <button class="outline-button" onclick={backToLists}><Icon name="left" size={16}/>一覧に戻る</button><span class="chip">プレイリスト {listId}</span>
              {:else if view==='technical'}
                <div class="filter-group"><span class="filter-label">表示内容</span><div class="segmented wrap" role="group" aria-label="技術データの分類">{#each techSections as p}<button class:chosen={techSection===p[0]} aria-pressed={techSection===p[0]} onclick={()=>{techSection=p[0];offset=0;}}>{p[1]}</button>{/each}</div></div>
                {#if techSection==='series'}<div class="filter-group"><label for="tech-metric">指標</label><select id="tech-metric" bind:value={techMetric} onchange={()=>offset=0}>{#each techMetrics as p}<option value={p[0]}>{p[1]}</option>{/each}</select></div>{/if}
                {#if techSection==='series'||techSection==='quality'||techSection==='network'||techSection==='routes'||techSection==='devices'}<div class="filter-group"><label for="tech-grain">技術粒度</label><select id="tech-grain" bind:value={techGrain} onchange={()=>offset=0}><option value="day">日別</option><option value="week">週別</option><option value="month">月別</option></select></div>{/if}
              {:else if view==='discovery'}
                <div class="filter-group"><span class="filter-label">候補の分類</span><div class="segmented wrap" role="group" aria-label="発掘の分類">{#each discoverySections as p}<button class:chosen={discoverySection===p[0]} aria-pressed={discoverySection===p[0]} onclick={()=>{discoverySection=p[0];offset=0;}}>{p[1]}</button>{/each}</div></div>
              {/if}
              {#if searchable}
                <div class="search-box"><Icon name="search" size={18}/><label class="sr-only" for="search">このデータを検索</label><input id="search" type="search" bind:value={search} placeholder="このデータを検索" autocomplete="off"/>{#if search}<button class="icon-button" title="検索をクリア" aria-label="検索をクリア" onclick={()=>{search='';q='';offset=0;}}><Icon name="close" size={15}/></button>{/if}</div>
              {/if}
            </div>
          {/if}
          {#if view==='history'&&historyLabel}<div class="history-jump" role="status"><span class="chip">{historyLabel} · 全期間で開始</span><button class="text-button compact" onclick={clearHistoryJump}>絞り込み解除</button>{#if historyOrigin}<button class="outline-button compact" onclick={returnHistory}><Icon name="left" size={15}/>元の画面・条件へ</button>{/if}</div>{/if}
        </section>
        {#if view==='technical'}<div class="tech-refresh-note"><span><Icon name="info" size={16}/> 同じ技術ZIPで追加指標のみ更新できます。元履歴・画像・印は変更しません。</span><button class="outline-button compact" disabled={busyImport} onclick={()=>startLimited('technical')}><Icon name="refresh" size={15}/>同じ技術ZIPで指標を更新</button></div>{/if}
        {#if dateError && temporal}
          <div class="panel"><Empty icon="info" title="期間を確認してください" text={dateError}/></div>
        {:else if view==='overview'}
          <TimelineExplorer {profileId} {from} {to} {media} {dark} {refreshId} onDetail={openDetail} onDiscovery={()=>navigate('discovery')}/>
        {:else if loading&&!(view==='technical'&&result)}
          <div class="panel loading-panel" role="status"><span class="spinner"></span>ローカルデータを集計しています…</div>
        {:else if queryError&&!(view==='technical'&&result)}
          <div class="panel"><Empty icon="info" title="集計できませんでした" text={queryError}><button class="outline-button" onclick={()=>refreshId++}><Icon name="refresh" size={17}/>再試行</button></Empty></div>
        {:else if result}
          {#if loading}<div class="timeline-loading" role="status"><span class="spinner"></span>明細ページを更新中 · 現在は直前の確定結果</div>{/if}
          {#if queryError}<div class="notice" role="alert"><Icon name="info" size={16}/><span>{queryError} 現在は直前の確定結果です。</span><button class="outline-button compact" onclick={()=>refreshId++}>再試行</button></div>{/if}
          <Stats items={result.summary || []}/>
          {#if result.note}<div class="data-note"><Icon name="info" size={17}/><p>{result.note}</p></div>{/if}
          {#if view==='technical'&&result.charts?.length}<TechnicalCharts charts={result.charts} {dark}/>{/if}
          {#if result.rows.length===0}
            <section class="panel"><Empty icon="folder" title="該当する記録はありません" text="まだ取り込まれていないか、選択した条件に該当する記録がありません。未計測・欠測はゼロとは区別しています。"><button class="outline-button" disabled={busyImport} onclick={startImport}><Icon name="import" size={17}/>ZIPを取り込む</button></Empty></section>
          {:else}
            <section class:panel={!isCards} class="results-section" aria-label="集計結果">
              <div class="results-head"><div><span class="eyebrow">{isCards?'CANDIDATES / 候補':'DETAILS / 明細'}</span><h2>{isCards?'候補一覧':hasChart?'数値の詳細':view==='playlists'&&listId!==undefined?'収録曲':meta.label+' 一覧'}</h2></div><span class="count-pill">{number(result.total)} 件</span></div>
              {#if result.total>displayLimit}<div class="pagination pagination-top" aria-label="上部ページ操作"><span>{number(result.offset+1)}–{number(Math.min(result.offset+result.rows.length,result.total))} / {number(result.total)} 件</span><div><button class="outline-button compact" aria-label="上部 前のページ" disabled={loading||result.offset===0} onclick={()=>offset=Math.max(0,(result?.offset??0)-displayLimit)}><Icon name="left" size={16}/>前へ</button><button class="outline-button compact" aria-label="上部 次のページ" disabled={loading||result.offset+result.rows.length>=result.total} onclick={()=>offset=(result?.offset??0)+displayLimit}>次へ<Icon name="chevron" size={16}/></button></div></div>{/if}
              {#if artworkError}<div class="notice" role="status"><Icon name="info" size={17}/><span>{artworkError}</span><button class="outline-button compact" onclick={()=>artworkEpoch++}>再読み込み</button></div>{/if}
              {#if isCards}<DiscoveryCards onDetail={openDetail} rows={result.rows} pending={pendingMarks} onMark={markRow} {onError} onFind={findLocal} {artworks} {onlineItems} {onlineEnabled} {onlineBusy} onArtwork={openArtwork}/>
              {:else}<DataTable onDetail={view==='rankings'||view==='history'||view==='library'||(view==='playlists'&&listId!==undefined)?openDetail:undefined} rows={result.rows} columns={result.columns} tracks={canTrack} {showArtwork} {artworks} {onlineItems} {onlineEnabled} {onlineBusy} onArtwork={openArtwork} {onError} onFind={findLocal} selectList={view==='playlists'&&listId===undefined?selectList:undefined}/>{/if}
              {#if result.total>0}
                <div class="pagination" aria-label="ページ切り替え"><span>{number(result.offset+1)}–{number(Math.min(result.offset+result.rows.length,result.total))} / {number(result.total)} 件</span><div><button class="outline-button compact" disabled={loading||result.offset===0} onclick={()=>offset=Math.max(0,(result?.offset??0)-displayLimit)}><Icon name="left" size={16}/>前へ</button><button class="outline-button compact" disabled={loading||result.offset+result.rows.length>=result.total} onclick={()=>offset=(result?.offset??0)+displayLimit}>次へ<Icon name="chevron" size={16}/></button></div></div>
              {/if}
            </section>
          {/if}
        {/if}
        {/if}
      {/if}
      {#if detail}<DetailDialog profileId={detail.profile} initial={detail.target} initialName={detail.name} from={detail.from} to={detail.to} media={detail.media} {dark} onClose={closeDetail}/>{/if}
      {#if artDialog}<ArtworkDialog profileId={artDialog.profile} title={artDialog.title} identity={artDialog.key} displayLocal={artworks[artworkToken(artDialog.key)]} displayOnline={onlineItemFor(artDialog.key,onlineItems)} {onlineEnabled} {onlineBusy} {onError} onClose={closeArtwork} onUpdated={()=>artworkEpoch++}/>{/if}
      <footer class="workspace-footer"><span>LISTENING ATLAS NEXT</span><span>端末内で分析 · 数値は取り込んだ記録に基づきます</span></footer>
    </main>
  </div>
</div>
