<script lang="ts">
  import {onMount} from 'svelte';
  import Icon from './Icon.svelte';
  import type {OnlineArtworkPause} from './bridge';
  import {pauseDescription,pauseTime,waitClock} from './artwork';
  export let enabled=false;
  export let loading=false;
  export let saving=false;
  export let error='';
  export let retryOff=false;
  export let count=0;
  export let total=0;
  export let failures=0;
  export let found=0;
  export let missing=0;
  export let ambiguous=0;
  export let deferred=0;
  export let pause:OnlineArtworkPause|null=null;
  export let checkError='';
  export let wide=false;
  export let resuming=false;
  export let busy=false;
  export let activePage=false;
  export let onToggle:(value:boolean)=>void;
  export let onRetry:()=>void;
  export let onWide:(value:boolean)=>void;
  let now=Date.now();
  let consentOpen=false;
  onMount(()=>{const timer=setInterval(()=>now=Date.now(),1000);return()=>clearInterval(timer);});
  $: remaining=pause?Math.max(0,pause.retryAt-now):0;
  $: canRetry=activePage&&!wide&&!busy&&!resuming&&!saving&&!loading&&remaining===0&&(failures>0||deferred>0||!!checkError);
</script>
<section class="art-network" aria-label="オンライン画像の設定">
  <div class="art-network-top">
    <div class="art-network-label"><span class="art-network-symbol"><Icon name="music" size={18}/></span><div><strong>オンラインジャケット画像</strong><span class="subtle">{loading?'設定確認中':enabled?'オン · プロファイル別':'オフ · プロファイル別'}</span></div></div>
    {#if retryOff}<button class="outline-button compact" disabled={saving||loading} onclick={()=>onToggle(false)}>オフ設定を再保存</button>
    {:else if enabled}<button class="outline-button compact" disabled={saving||loading} onclick={()=>onToggle(false)}>オフにする</button>
    {:else}<button class="outline-button compact" aria-expanded={consentOpen} disabled={saving||loading} onclick={()=>consentOpen=!consentOpen}>{consentOpen?'画像設定を閉じる':'画像設定'}</button>{/if}
  </div>
  {#if !enabled&&consentOpen}
    <p class="art-network-text">オンにすると、表示ページ内の確定したアーティスト名とアルバム名を MusicBrainz に、照合した作品IDを Cover Art Archive / Internet Archive に送って、代表ジャケットを自動表示します。プロフィール名・全履歴・Spotify ID・音源は送信しません。通信元IPは接続先に伝わります。外部画像には権利者があり、照合が不確かな場合は表示しません。オフにすると自動画像の表示・取得を停止し、キャッシュを削除します（手動画像は残ります）。</p><button class="primary-button compact consent-confirm" disabled={saving||loading} onclick={()=>{consentOpen=false;onToggle(true);}}>オンラインのジャケット画像を表示</button>
  {:else if enabled}
    <div class="art-network-status" role="status">
      {#if activePage}
        <span>{wide?'1ページ最大40件 · 集計優先（画像の新規照会なし）':'1ページ最大8件 · 順次取得'}</span>
        {#if total}
          <span>{busy?'照合中':deferred>0?'取得状況':'照合完了'} {count}/{total} 盤（表示ページ内・重複除去）</span>
          <span class="art-count">画像あり <b>{found}</b></span>
          <span class="art-count">未発見 <b>{missing}</b></span>
          <span class="art-count">照合保留 <b>{ambiguous}</b></span>
          <span class="art-count" class:art-count-error={failures>0}>実試行エラー <b>{failures}</b></span>
          <span class="art-count">未照会 <b>{deferred}</b></span>
        {/if}
      {:else}<span>画像対象ページを表示すると自動取得します（停止中は手動再試行まで照会しません）。</span>{/if}
    </div>
    {#if pause||checkError}
      <div class="art-pause" role="status">
        <Icon name="info" size={18}/>
        <div class="art-pause-copy">
          <strong>オンライン取得を一時停止</strong>
          <p>{pause?pauseDescription(pause):checkError}</p>
          {#if pause}<p class="art-pause-time">{#if remaining>0}再試行可能：{pauseTime(pause.retryAt)}（残り {waitClock(remaining)}）{:else}再試行可能になりました。自動では再送しません。{/if}</p>{/if}
          <p class="subtle">集計・手動画像・取得済み画像は引き続き利用できます。</p>
          {#if activePage}<div class="art-pause-actions">
            <button class="outline-button compact" disabled={!canRetry} onclick={onRetry}>{resuming?'確認中…':'再試行'}</button>
            <button class="text-button compact" disabled={resuming||busy} onclick={()=>onWide(!wide)}>{wide?'8件表示に戻す':'集計を40件表示'}</button>
          </div>{/if}
        </div>
      </div>
    {:else if activePage&&(failures>0||deferred>0)}
      <button class="text-button compact" disabled={!canRetry} onclick={onRetry}>再試行</button>
    {/if}
    <details class="art-network-info"><summary>送信内容と画像の出典</summary><p>表示ページの名義・盤名のみ MusicBrainz へ送り、確定した作品IDで Cover Art Archive / Internet Archive を参照します。代表盤画像のため、実際に聴いた版とは異なる場合があります。外部画像の権利は各権利者に帰属します。通信元IPは接続先に伝わります。オフにすると自動画像キャッシュを削除し、手動画像は残します。送信済みの照会は取り消せません。</p></details>
  {/if}
  {#if error}<p class="error-text" role="alert">{error}</p>{/if}
</section>
