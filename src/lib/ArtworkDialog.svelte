<script lang="ts">
  import {locale,message as messageKey,setLanguage,languageOptions} from "./i18n";

  import {onMount} from 'svelte';
  import Icon from './Icon.svelte';
  import ArtworkSource from './ArtworkSource.svelte';
  import {artworkLookup,pickArtwork,removeArtwork,type ArtworkKey,type ArtworkItem,type OnlineArtworkItem} from './bridge';
  import {scopeKeys,artworkData,sourceLabel,onlineImage,onlineAlbumKey,statusLabel} from './artwork';
  export let profileId:string;
  export let title:string;
  export let identity:ArtworkKey;
  export let displayLocal:ArtworkItem|undefined=undefined;
  export let displayOnline:OnlineArtworkItem|undefined=undefined;
  export let onlineEnabled=false;
  export let onlineBusy=false;
  export let onClose:()=>void;
  export let onError:(message:string)=>void=()=>{};
  export let onUpdated:()=>void;
  let dialog:HTMLDialogElement;
  let scopes=scopeKeys(identity);
  $: scopes=$locale.read(scopeKeys(identity));
  let selected=0;
  let images:(ArtworkItem|undefined)[]=[];
  let busy=false;
  let loading=false;
  let manualLoaded=false;
  let message='';
  let error=false;
  let alive=true;
  $: active=scopes[selected];
  $: current=images[selected];
  $: preview=artworkData(current?.data);
  $: shownLocal=artworkData(displayLocal?.data);
  $: shownAuto=onlineEnabled?onlineImage(displayOnline):undefined;
  $: shown=shownLocal||shownAuto;
  $: shownLabel=shownLocal?sourceLabel(displayLocal?.source):shownAuto?$locale.t("ui.artwork.009"):statusLabel(displayOnline,Boolean(onlineAlbumKey(identity)),onlineEnabled,onlineBusy);
  $: canRemove=!!active&&current?.source===active.scope&&!!preview;
  onMount(()=>{
    dialog.showModal();
    return()=>{alive=false;};
  });
  async function load(){
    loading=true;manualLoaded=true;error=false;message='';
    try{
      const result=await artworkLookup(profileId,scopes.map(s=>s.key));
      if(alive)images=result.items;
    }catch{if(alive){error=true;message=messageKey("ui.artwork-dialog.001");}}
    finally{if(alive)loading=false;}
  }
  function switchScope(index:number){selected=index;message='';error=false;}
  async function pick(){
    if(!active||busy||loading)return;
    const index=selected,scope=active;
    busy=true;message='';error=false;
    try{
      const value=await pickArtwork(profileId,scope.key);
      if(!alive)return;
      if(value===null){message=messageKey("ui.artwork-dialog.002");return;}
      if(!artworkData(value.data)||value.source!==scope.scope)throw new Error('Invalid image');
      const updated=[...images];updated[index]={key:scope.key,...value};images=updated;
      message=messageKey("ui.artwork-dialog.003");
      onUpdated();
    }catch{if(alive){error=true;message=messageKey("ui.artwork-dialog.004");}}
    finally{if(alive)busy=false;}
  }
  async function remove(){
    if(!active||busy||loading||!canRemove)return;
    const index=selected,scope=active;
    busy=true;message='';error=false;
    try{
      await removeArtwork(profileId,scope.key);
      if(!alive)return;
      const updated=[...images];updated[index]={key:scope.key,source:null,data:null};images=updated;
      message=messageKey("ui.artwork-dialog.005");
      onUpdated();
    }catch{if(alive){error=true;message=messageKey("ui.artwork-dialog.006");}}
    finally{if(alive)busy=false;}
  }
  function dismiss(){if(!busy)dialog.close();}
</script>
<dialog class="art-dialog" bind:this={dialog} aria-labelledby="art-dialog-title" onclose={onClose} oncancel={e=>{if(busy)e.preventDefault();}}>
  <div class="art-dialog-head"><div><span class="eyebrow">{$locale.t("ui.artwork-dialog.007")}</span><h2 id="art-dialog-title">{$locale.t("ui.artwork-dialog.008")}</h2><p class="subtle">{title}</p></div><button type="button" class="icon-button" aria-label={$locale.t("ui.artwork-dialog.009")} disabled={busy} onclick={dismiss}><Icon name="close" size={19}/></button></div>
  <div class="art-dialog-body">
    <div class="art-preview-row">
      <div class="art-preview">{#if shown}<img src={shown} alt={title+$locale.t("ui.artwork-dialog.010")+shownLabel}/>{:else}<Icon name="music" size={45}/><span>{shownLabel}</span>{/if}</div>
      <div class="art-preview-copy"><h3>{shownLabel}</h3>
        {#if shownLocal}<p>{$locale.t("ui.artwork-dialog.011")}</p>
        {:else if shownAuto}<p>{$locale.t("ui.artwork-dialog.012")}</p><ArtworkSource mbid={displayOnline?.mbid} {title} {onError}/>
        {:else}<p>{onlineEnabled?$locale.t("ui.artwork-dialog.013"):$locale.t("ui.artwork-dialog.014")}</p>{/if}
      </div>
    </div>
    <details class="manual-art" ontoggle={e=>{if(e.currentTarget.open&&!manualLoaded)void load();}}>
      <summary>{$locale.t("ui.artwork-dialog.015")}</summary>
      <div class="manual-art-body">
    {#if scopes.length>1}
      <div class="segmented wrap" role="group" aria-label={$locale.t("ui.artwork-dialog.016")}>
        {#each scopes as scope,i}<button type="button" class:chosen={selected===i} aria-pressed={selected===i} disabled={busy||loading} onclick={()=>switchScope(i)}>{scope.label}</button>{/each}
      </div>
    {/if}
    {#if active}
      <div class="art-preview-row">
        <div class="art-preview">
          {#if preview}<img src={preview} alt={$locale.read((title+$locale.t("ui.artwork-dialog.010")+sourceLabel(current?.source)))}/>{:else}<Icon name="music" size={50}/><span>{$locale.t("ui.artwork.006")}</span>{/if}
        </div>
        <div class="art-preview-copy">
          <h3>{active.label}</h3>
          {#if active.scope==='track'}<p>{$locale.t("ui.artwork-dialog.017")}</p>
          {:else}<p>{$locale.t("ui.artwork-dialog.018")}</p>{/if}
          <p class="subtle">{$locale.t("ui.artwork-dialog.019")}</p>
        </div>
      </div>
      {#if loading}<p class="subtle" role="status">{$locale.t("ui.artwork-dialog.020")}</p>{/if}
      {#if error&&!current&&!busy&&!loading}<button type="button" class="outline-button compact" onclick={load}>{$locale.t("ui.app.175")}</button>{/if}
      {#if message}<p class:error-text={error} class="art-message" role="status">{$locale.text(message)}</p>{/if}
      <div class="art-dialog-actions">
        <button type="button" class="primary-button" disabled={busy||loading} onclick={pick}><Icon name="folder" size={17}/>{busy?$locale.t("ui.artwork-dialog.021"):preview?$locale.t("ui.artwork-dialog.022"):$locale.t("ui.artwork-dialog.023")}</button>
        <button type="button" class="outline-button" disabled={busy||loading||!canRemove} onclick={remove}>{$locale.t("ui.artwork-dialog.024")}</button>
      </div>
    {:else}<p class="subtle">{$locale.t("ui.artwork-dialog.025")}</p>{/if}
      </div>
    </details>
  </div>
  <div class="art-dialog-footer"><Icon name="shield" size={16}/><span>{$locale.t("ui.artwork-dialog.026")}</span></div>
</dialog>


