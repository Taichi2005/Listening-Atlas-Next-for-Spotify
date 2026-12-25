<script lang="ts">
 import {onMount,onDestroy} from 'svelte';
 import {locale,errorMessageKey} from './i18n';
 import {previewPlaylistRefresh,applyPlaylistRefresh,discardPlaylistRefresh,status,cancel,type Job} from './bridge';
 import {validRestoreResult,type PlaylistRestoreResult} from './playlist';
 import Icon from './Icon.svelte';
 export let profileId:string;
 export let profileName:string;
 export let onClose:()=>void;
 export let onCommitted:()=>void;
 let dialog:HTMLDialogElement;
 let phase:'intro'|'previewing'|'ready'|'applying'|'done'|'error'|'cancelled'='intro';
 let job:Job|null=null,preview:PlaylistRestoreResult|null=null,token='',jobId='',error='',confirmed=false,cancelPending=false,closing=false,alive=true;
 let timer:ReturnType<typeof setTimeout>|undefined;
 $: busy=phase==='previewing'||phase==='applying';
 $: displayedJob=$locale.localize(job);
 const metrics=[['lists','lists'],['items','tracks'],['namedLists','named'],['missingNames','missingNames'],['emptyLists','empty'],['heldEmptyLists','heldEmpty'],['alreadyKnown','known'],['toRestore','metadataCount'],['restorableNamedLists','restoreCount']] as const;
 onMount(()=>{dialog.showModal();});
 onDestroy(()=>{alive=false;clearTimeout(timer);if(token)void discardPlaylistRefresh(profileId,token).catch(()=>{});if(jobId)void cancel(jobId).catch(()=>{});});
 async function disposeToken(){const old=token;token='';if(old)await discardPlaylistRefresh(profileId,old);}
 async function close(){if(busy||closing)return;closing=true;try{await disposeToken();onClose();}catch(e){error=errorMessageKey(e);closing=false;}}
 async function begin(){
  if(busy||closing)return;phase='previewing';preview=null;confirmed=false;job=null;error='';
  try{await disposeToken();const id=await previewPlaylistRefresh(profileId);if(!alive){if(id)void cancel(id).catch(()=>{});return;}if(!id){phase='intro';return;}jobId=id;await poll();}
  catch(e){if(alive){phase='error';error=errorMessageKey(e);}}
 }
 async function apply(){
  if(phase!=='ready'||!preview||!preview.toRestore||!token||!confirmed||closing)return;
  const accepted=token;token='';phase='applying';job=null;error='';
  try{const id=await applyPlaylistRefresh(profileId,accepted);if(!alive){void cancel(id).catch(()=>{});return;}jobId=id;await poll();}
  catch(e){if(alive){phase='error';error=errorMessageKey(e);}}
 }
 async function poll(){
  const id=jobId;if(!id||!alive)return;
  try{const next=await status(id);if(!alive||id!==jobId)return;job=next;
   if(next.phase==='running'){timer=setTimeout(()=>void poll(),350);return;}
   jobId='';cancelPending=false;
   if(next.phase==='done'){
    if(phase==='previewing'&&validRestoreResult(next.result,true)){preview=next.result;token=preview.token??'';phase='ready';}
    else if(phase==='applying'&&validRestoreResult(next.result,false)){preview=next.result;phase='done';onCommitted();}
    else{phase='error';error='ui.playlist.error';}
   }else if(next.phase==='cancelled'){phase='cancelled';}
   else{phase='error';error=errorMessageKey(next.errorKey??next.error);}
  }catch(e){if(alive&&jobId===id){error=errorMessageKey(e);timer=setTimeout(()=>void poll(),1500);}}
 }
 async function stop(){if(!jobId||cancelPending)return;cancelPending=true;try{await cancel(jobId);}catch(e){cancelPending=false;error=errorMessageKey(e);}}
</script>
<dialog class="history-update-dialog playlist-restore-dialog" bind:this={dialog} aria-labelledby="playlist-restore-title" oncancel={event=>{event.preventDefault();if(busy)void stop();else void close();}}>
 <div class="dialog-head"><div><span class="eyebrow">{profileName}</span><h2 id="playlist-restore-title">{$locale.t('ui.playlist.dialogTitle')}</h2></div><button class="icon-button" aria-label={$locale.t('ui.app.076')} disabled={busy||closing} onclick={close}><Icon name="close"/></button></div>
 <div class="history-update-body">
  <p>{$locale.t('ui.playlist.intro')}</p><p class="subtle">{$locale.t('ui.playlist.policy')}</p>
  {#if busy}
   <div class="loading-panel" role="status"><span class="spinner"></span><span>{phase==='previewing'?$locale.t('ui.playlist.checking'):$locale.t('ui.playlist.applying')}{#if displayedJob?.label}<br/>{displayedJob.label}{/if}</span></div>
   {#if job&&job.total>0}<progress max={job.total} value={Math.min(job.done,job.total)} aria-label={$locale.t('ui.app.083')}></progress>{/if}
   <button class="outline-button" disabled={cancelPending||!jobId} onclick={stop}>{$locale.t('ui.app.081')}</button>
  {/if}
  {#if (phase==='ready'||phase==='done')&&preview}
   <h3>{$locale.t(phase==='done'?'ui.playlist.done':'ui.playlist.preview')}</h3>
   <div class="notice playlist-match"><Icon name="check" size={17}/><div><strong>{$locale.t(preview.match==='known_playlist_zip'?'ui.playlist.knownZip':'ui.playlist.match')}</strong>{#if preview.knownAccountReceipt}<p class="subtle">{$locale.t('ui.playlist.receipt')}</p>{/if}</div></div>
   <div class="insight-grid three playlist-restore-counts">{#each metrics as [key,label]}<article class="insight-tile" class:highlight={key==='restorableNamedLists'||key==='toRestore'}><div class="eyebrow">{$locale.t('ui.playlist.'+label)}</div><strong class="insight-value">{$locale.number(preview[key])}</strong></article>{/each}</div>
   {#if preview.heldEmptyLists>0}<p class="notice">{$locale.t('ui.playlist.heldEmptyNote')}</p>{/if}
   <div class="notice"><Icon name="shield" size={18}/><div><strong>{$locale.t('ui.playlist.kept')}</strong><p>{$locale.t('ui.playlist.keptText')}</p></div></div>
   {#if phase==='ready'}{#if preview.toRestore===0}<p class="notice">{$locale.t('ui.playlist.noChange')}</p>{/if}<p class="subtle">{$locale.t('ui.playlist.expiry')}</p>{/if}
  {/if}
  {#if error}<p class="notice" role="alert">{$locale.text(error)}</p>{/if}
  {#if phase==='cancelled'}<p class="notice" role="status">{$locale.t('ui.playlist.cancelled')}</p>{/if}
 </div>
 <div class="history-update-footer">
  {#if phase==='ready'&&preview&&preview.toRestore>0}<label class="update-confirm"><input type="checkbox" bind:checked={confirmed}/><span>{$locale.t('ui.playlist.account')}<small class="subtle">{$locale.t('ui.playlist.accountNote')}</small></span></label>{/if}
  {#if phase==='intro'||phase==='error'||phase==='cancelled'}<button class="primary-button" disabled={closing} onclick={begin}><Icon name="import" size={17}/>{$locale.t('ui.playlist.pick')}</button>{/if}
  {#if phase==='ready'&&preview&&preview.toRestore>0}<button class="primary-button" disabled={!confirmed||closing||!token} onclick={apply}>{$locale.t('ui.playlist.apply',{count:preview.toRestore})}</button>{/if}
  <button class="outline-button" disabled={busy||closing} onclick={close}>{$locale.t(phase==='ready'?'ui.playlist.discard':'ui.app.076')}</button>
 </div>
</dialog>
