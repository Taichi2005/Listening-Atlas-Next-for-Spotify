<script lang="ts">
 import {onMount,onDestroy} from 'svelte';
 import {locale,errorMessageKey} from './i18n';
 import {previewHistoryUpdate,applyHistoryUpdate,discardHistoryUpdate,status,cancel,type Job} from './bridge';
 import {shownCount} from './advanced';
 import Icon from './Icon.svelte';
 export let profileId:string;
 export let profileName:string;
 export let onClose:()=>void;
 export let onCommitted:()=>void;
 type Coverage={rows:number,firstUtc:number|null,lastUtc:number|null};
 type Preview={kind:string;token?:string;source:string;counts:Record<string,number>;oldCoverage:Coverage;incomingCoverage:Coverage;resultCoverage:Coverage;addedCoverage?:Coverage;oldPrimarySource?:string|null;primarySource?:string|null;oldPrimaryRows?:number;resultPrimaryRows?:number;outsidePrimary?:{oldRows:number,resultRows:number};accountRowsKeptSeparate?:number;legacyPrecisionRows?:number;exactZip?:boolean;noChange?:boolean};
 let dialog:HTMLDialogElement;
 let phase:'intro'|'previewing'|'ready'|'applying'|'done'|'error'|'cancelled'='intro';
 let job:Job|null=null;
 let preview:Preview|null=null,token='',confirmed=false,jobId='',cancelPending=false,closing=false,error='',alive=true;
 let timer:ReturnType<typeof setTimeout>|undefined;
 $: busy=phase==='previewing'||phase==='applying';
 $: shownJob=$locale.localize(job);
 const countKeys=['incoming','existing','added','duplicates','ambiguous','rejected','oldOnly','removed'] as const;
 const coverageKeys=['oldCoverage','incomingCoverage','resultCoverage'] as const;
 const labels={oldCoverage:'ui.next.update.oldCoverage',incomingCoverage:'ui.next.update.newCoverage',resultCoverage:'ui.next.update.resultCoverage'};
 function date(v:unknown){if(typeof v!=='number'||!Number.isFinite(v))return '?';return new Intl.DateTimeFormat($locale.intl,{timeZone:'Asia/Tokyo',year:'numeric',month:'short',day:'numeric',hour:'2-digit',minute:'2-digit',hourCycle:'h23'}).format(new Date(v*1000));}
 function source(v:unknown){return v==='extended'?$locale.t('ui.import-result-summary.008'):v==='account'?$locale.t('ui.import-result-summary.007'):'?';}
 onMount(()=>{dialog.showModal();});
 onDestroy(()=>{alive=false;clearTimeout(timer);if(token)void discardHistoryUpdate(profileId,token).catch(()=>{});if(jobId)void cancel(jobId).catch(()=>{});});
 async function clearToken(){const old=token;token='';if(old)await discardHistoryUpdate(profileId,old);}
 async function close(){if(busy||closing)return;closing=true;try{await clearToken();onClose();}catch(e){error=errorMessageKey(e);closing=false;}}
 async function begin(){if(busy||closing)return;phase='previewing';preview=null;confirmed=false;error='';job=null;
 try{await clearToken();const id=await previewHistoryUpdate(profileId);if(!alive){if(id)void cancel(id);return;}if(!id){phase='intro';return;}jobId=id;await poll();}
 catch(e){if(alive){error=errorMessageKey(e);phase='error';}}}
 async function apply(){if(phase!=='ready'||!token||!confirmed||!preview||(preview.counts.added??0)<=0)return;const accepted=token;token='';phase='applying';error='';job=null;
 try{const id=await applyHistoryUpdate(profileId,accepted);if(!alive){void cancel(id);return;}jobId=id;await poll();}
 catch(e){if(alive){error=errorMessageKey(e);phase='error';}}}
 async function poll(){const id=jobId;if(!id||!alive)return;
 try{const next=await status(id);if(!alive||id!==jobId)return;job=next;
 if(next.phase==='running'){timer=setTimeout(()=>void poll(),350);return;}jobId='';cancelPending=false;
 if(next.phase==='done'){
  if(phase==='previewing'&&next.result?.kind==='history_update_preview'&&typeof next.result?.token==='string'&&next.result?.counts){preview=next.result;token=next.result.token;phase='ready';}
  else if(phase==='applying'&&next.result?.kind==='history_update'){preview=next.result;phase='done';onCommitted();}
  else{phase='error';error='ui.next.update.error';}
 }else if(next.phase==='cancelled'){phase='cancelled';}else{phase='error';error=next.errorKey??errorMessageKey(next.error);}
 }catch(e){if(alive&&id===jobId){error=errorMessageKey(e);timer=setTimeout(()=>void poll(),1500);}}}
 async function stop(){if(!jobId||cancelPending)return;cancelPending=true;try{await cancel(jobId);}catch(e){error=errorMessageKey(e);cancelPending=false;}}
</script>
<dialog class="history-update-dialog" bind:this={dialog} oncancel={e=>{e.preventDefault();if(busy)void stop();else void close();}} aria-labelledby="update-title">
 <div class="dialog-head"><div><span class="eyebrow">{profileName}</span><h2 id="update-title">{$locale.t('ui.next.update.title')}</h2></div><button class="icon-button" aria-label={$locale.t('ui.app.076')} disabled={busy||closing} onclick={close}><Icon name="close"/></button></div>
 <div class="history-update-body">
  <p>{$locale.t('ui.next.update.intro')}</p>
  <p class="subtle">{$locale.t('ui.next.update.policy')} {$locale.t('ui.next.update.precision')}</p>
  {#if busy}
   <div class="loading-panel" role="status"><span class="spinner"></span><span>{phase==='previewing'?$locale.t('ui.next.update.previewing'):$locale.t('ui.next.update.applying')}{#if shownJob?.label}<br/>{shownJob.label}{/if}</span></div>
   {#if job&&job.total>0}<progress max={job.total} value={job.done}></progress>{/if}
   <button class="outline-button" disabled={cancelPending||!jobId} onclick={stop}>{$locale.t('ui.app.081')}</button>
  {/if}
  {#if phase==='ready'||phase==='done'}
   {#if preview}
   <h3>{$locale.t(phase==='ready'?'ui.next.update.preview':'ui.next.update.done')}</h3>
   <div class="insight-grid three">{#each countKeys as key}<article class="insight-tile" class:highlight={key==='added'}><div class="eyebrow">{$locale.t('ui.next.update.'+key)}</div><strong class="insight-value">{shownCount(preview.counts[key])}</strong></article>{/each}</div>
   <div class="insight-grid three update-coverage">{#each coverageKeys as key}<article class="insight-tile"><h4>{$locale.t(labels[key])}</h4><strong>{shownCount(preview[key]?.rows)}</strong><p class="subtle">{date(preview[key]?.firstUtc)} — {date(preview[key]?.lastUtc)} JST</p></article>{/each}</div>
   <div class="notice"><Icon name="shield" size={18}/><div><strong>{$locale.t('ui.next.update.preserved')}</strong><p>{$locale.t('ui.next.update.preserved.desc')}</p></div></div>
   <dl class="insight-pairs"><dt>{$locale.t('ui.next.update.source')}</dt><dd>{source(preview.oldPrimarySource)} → {source(preview.primarySource)} ({shownCount(preview.oldPrimaryRows)} → {shownCount(preview.resultPrimaryRows)})</dd><dt>{$locale.t('ui.next.update.outside')}</dt><dd>{shownCount(preview.outsidePrimary?.oldRows)} → {shownCount(preview.outsidePrimary?.resultRows)}</dd></dl>
   {#if preview.oldPrimarySource!==preview.primarySource}<p class="notice">{$locale.t('ui.next.update.primaryChange')}</p>{/if}
   {#if phase==='ready'}
    {#if preview.counts.added===0}<p class="notice">{$locale.t(preview.counts.ambiguous?'ui.next.update.noneEligible':'ui.next.update.same')}</p>{/if}{#if preview.exactZip}<p class="notice">{$locale.t('ui.next.update.exactZip')}</p>{/if}

    <p class="subtle">{$locale.t('ui.next.update.account.note')} {$locale.t('ui.next.update.expiry')}</p>
   {/if}
   {/if}
  {/if}
  {#if error}<p class="notice" role="alert">{$locale.text(error)}</p>{/if}
  {#if phase==='cancelled'}<p class="notice" role="status">{$locale.t('ui.next.update.cancelled')}</p>{/if}
 </div>
 <div class="history-update-footer">{#if phase==='ready'&&preview}<label class="update-confirm"><input type="checkbox" bind:checked={confirmed}/><span>{$locale.t("ui.next.update.account")}</span></label>{/if}
 {#if phase==='intro'||phase==='error'||phase==='cancelled'}<button class="primary-button" disabled={closing} onclick={begin}><Icon name="import" size={17}/>{$locale.t('ui.next.update.pick')}</button>{/if}
 {#if phase==='ready'&&preview}<button class="primary-button" disabled={!confirmed||closing||!preview.counts.added} onclick={apply}>{$locale.t('ui.next.update.apply',{count:shownCount(preview.counts.added)})}</button>{/if}
 <button class="outline-button" disabled={busy||closing} onclick={close}>{$locale.t(phase==='ready'?'ui.next.update.cancel':'ui.app.076')}</button>
 </div>
</dialog>
