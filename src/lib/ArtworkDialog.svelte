<script lang="ts">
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
  $: shownLabel=shownLocal?sourceLabel(displayLocal?.source):shownAuto?'代表ジャケット':statusLabel(displayOnline,Boolean(onlineAlbumKey(identity)),onlineEnabled,onlineBusy);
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
    }catch{if(alive){error=true;message='画像の確認に失敗しました。再読み込みしてください。';}}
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
      if(value===null){message='画像の選択を取り消しました。';return;}
      if(!artworkData(value.data)||value.source!==scope.scope)throw new Error('Invalid image');
      const updated=[...images];updated[index]={key:scope.key,...value};images=updated;
      message='画像を保存しました。';
      onUpdated();
    }catch{if(alive){error=true;message='画像を保存できませんでした。対応する画像形式・サイズと識別情報を確認してください。既存の画像はそのままです。';}}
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
      message='選択した範囲の画像を解除しました。';
      onUpdated();
    }catch{if(alive){error=true;message='画像を解除できませんでした。再試行してください。';}}
    finally{if(alive)busy=false;}
  }
  function dismiss(){if(!busy)dialog.close();}
</script>
<dialog class="art-dialog" bind:this={dialog} aria-labelledby="art-dialog-title" onclose={onClose} oncancel={e=>{if(busy)e.preventDefault();}}>
  <div class="art-dialog-head"><div><span class="eyebrow">ARTWORK / ジャケット画像</span><h2 id="art-dialog-title">画像の詳細</h2><p class="subtle">{title}</p></div><button type="button" class="icon-button" aria-label="画像の詳細を閉じる" disabled={busy} onclick={dismiss}><Icon name="close" size={19}/></button></div>
  <div class="art-dialog-body">
    <div class="art-preview-row">
      <div class="art-preview">{#if shown}<img src={shown} alt={title+' の'+shownLabel}/>{:else}<Icon name="music" size={45}/><span>{shownLabel}</span>{/if}</div>
      <div class="art-preview-copy"><h3>{shownLabel}</h3>
        {#if shownLocal}<p>手動で保存した画像を優先表示しています。</p>
        {:else if shownAuto}<p>MusicBrainz / Cover Art Archive の代表ジャケットです。聴取した版と異なる場合があります。</p><ArtworkSource mbid={displayOnline?.mbid} {title} {onError}/>
        {:else}<p>{onlineEnabled?'照合できない画像は表示しません。':'自動表示を有効にすると、明確な名義と盤名から代表ジャケットを照合します。'}</p>{/if}
      </div>
    </div>
    <details class="manual-art" ontoggle={e=>{if(e.currentTarget.open&&!manualLoaded)void load();}}>
      <summary>補助設定 · 手動画像を管理</summary>
      <div class="manual-art-body">
    {#if scopes.length>1}
      <div class="segmented wrap" role="group" aria-label="画像の適用範囲">
        {#each scopes as scope,i}<button type="button" class:chosen={selected===i} aria-pressed={selected===i} disabled={busy||loading} onclick={()=>switchScope(i)}>{scope.label}</button>{/each}
      </div>
    {/if}
    {#if active}
      <div class="art-preview-row">
        <div class="art-preview">
          {#if preview}<img src={preview} alt={title+' の'+sourceLabel(current?.source)}/>{:else}<Icon name="music" size={50}/><span>画像なし</span>{/if}
        </div>
        <div class="art-preview-copy">
          <h3>{active.label}</h3>
          {#if active.scope==='track'}<p>この曲だけに適用し、アルバム画像より優先されます。</p>
          {:else}<p>このアルバム識別情報に一致する記録に共有されます。同名の別盤を区別したい場合は曲個別を使ってください。</p>{/if}
          <p class="subtle">端末内のファイルのみ。元画像は変更されません。</p>
        </div>
      </div>
      {#if loading}<p class="subtle" role="status">保存画像を確認中…</p>{/if}
      {#if error&&!current&&!busy&&!loading}<button type="button" class="outline-button compact" onclick={load}>再読み込み</button>{/if}
      {#if message}<p class:error-text={error} class="art-message" role="status">{message}</p>{/if}
      <div class="art-dialog-actions">
        <button type="button" class="primary-button" disabled={busy||loading} onclick={pick}><Icon name="folder" size={17}/>{busy?'処理中…':preview?'画像を差し替える':'画像を選ぶ'}</button>
        <button type="button" class="outline-button" disabled={busy||loading||!canRemove} onclick={remove}>画像を解除</button>
      </div>
    {:else}<p class="subtle">識別情報が不足しているため保存できません。</p>{/if}
      </div>
    </details>
  </div>
  <div class="art-dialog-footer"><Icon name="shield" size={16}/><span>手動画像は端末内に保存され、オンラインの照合先へ送信されません。</span></div>
</dialog>


