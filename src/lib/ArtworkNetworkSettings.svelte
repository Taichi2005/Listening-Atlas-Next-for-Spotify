<script lang="ts">
  import Icon from './Icon.svelte';
  export let enabled=false;
  export let loading=false;
  export let saving=false;
  export let error='';
  export let retryOff=false;
  export let count=0;
  export let total=0;
  export let failures=0;
  export let busy=false;
  export let activePage=false;
  export let onToggle:(value:boolean)=>void;
  export let onRetry:()=>void;
</script>
<section class="art-network" aria-label="オンライン画像の設定">
  <div class="art-network-top">
    <div class="art-network-label"><span class="art-network-symbol"><Icon name="music" size={18}/></span><div><strong>オンラインジャケット画像</strong><span class="subtle">{loading?'設定確認中':enabled?'オン · プロファイル別':'オフ · プロファイル別'}</span></div></div>
    {#if retryOff}<button class="outline-button compact" disabled={saving||loading} onclick={()=>onToggle(false)}>オフ設定を再保存</button>
    {:else if enabled}<button class="outline-button compact" disabled={saving||loading} onclick={()=>onToggle(false)}>オフにする</button>
    {:else}<button class="primary-button compact" disabled={saving||loading} onclick={()=>onToggle(true)}>オンラインのジャケット画像を表示</button>{/if}
  </div>
  {#if !enabled}
    <p class="art-network-text">オンにすると、表示ページ内の確定したアーティスト名とアルバム名を MusicBrainz に、照合した作品IDを Cover Art Archive / Internet Archive に送って、代表ジャケットを自動表示します。プロフィール名・全履歴・Spotify ID・音源は送信しません。通信元IPは接続先に伝わります。外部画像には権利者があり、照合が不確かな場合は表示しません。オフにすると自動画像の表示・取得を停止し、キャッシュを削除します（手動画像は残ります）。</p>
  {:else}
    <div class="art-network-status" role="status">
      {#if activePage}
        <span>1ページ最大8件 · 順次取得</span>
        {#if total}<span>{busy?'照合中':'照合完了'} {count}/{total} 盤</span>{/if}
        {#if failures}<span>{failures} 盤を取得できませんでした</span><button class="text-button compact" disabled={busy} onclick={onRetry}>再試行</button>{/if}
      {:else}<span>画像対象ページを表示すると自動取得します。</span>{/if}
    </div>
    <details class="art-network-info"><summary>送信内容と画像の出典</summary><p>表示ページの名義・盤名のみ MusicBrainz へ送り、確定した作品IDで Cover Art Archive / Internet Archive を参照します。代表盤画像のため、実際に聴いた版とは異なる場合があります。外部画像の権利は各権利者に帰属します。通信元IPは接続先に伝わります。オフにすると自動画像キャッシュを削除し、手動画像は残します。送信済みの照会は取り消せません。</p></details>
  {/if}
  {#if error}<p class="error-text" role="alert">{error}</p>{/if}
</section>

