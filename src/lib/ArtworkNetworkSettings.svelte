<script lang="ts">
  import {locale,message as messageKey,setLanguage,languageOptions} from "./i18n";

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
<section class="art-network" aria-label={$locale.t("ui.artwork-network-settings.001")}>
  <div class="art-network-top">
    <div class="art-network-label"><span class="art-network-symbol"><Icon name="music" size={18}/></span><div><strong>{$locale.t("ui.artwork-network-settings.002")}</strong><span class="subtle">{loading?$locale.t("ui.artwork-network-settings.003"):enabled?$locale.t("ui.artwork-network-settings.004"):$locale.t("ui.artwork-network-settings.005")}</span></div></div>
    {#if retryOff}<button class="outline-button compact" disabled={saving||loading} onclick={()=>onToggle(false)}>{$locale.t("ui.artwork-network-settings.006")}</button>
    {:else if enabled}<button class="outline-button compact" disabled={saving||loading} onclick={()=>onToggle(false)}>{$locale.t("ui.artwork-network-settings.007")}</button>
    {:else}<button class="outline-button compact" aria-expanded={consentOpen} disabled={saving||loading} onclick={()=>consentOpen=!consentOpen}>{consentOpen?$locale.t("ui.artwork-network-settings.008"):$locale.t("ui.artwork-network-settings.009")}</button>{/if}
  </div>
  {#if !enabled&&consentOpen}
    <p class="art-network-text">{$locale.t("ui.artwork-network-settings.010")}</p><button class="primary-button compact consent-confirm" disabled={saving||loading} onclick={()=>{consentOpen=false;onToggle(true);}}>{$locale.t("ui.artwork-network-settings.011")}</button>
  {:else if enabled}
    <div class="art-network-status" role="status">
      {#if activePage}
        <span>{wide?$locale.t("ui.artwork-network-settings.012"):$locale.t("ui.artwork-network-settings.013")}</span>
        {#if total}
          <span>{busy?$locale.t("ui.artwork-network-settings.014"):deferred>0?$locale.t("ui.artwork-network-settings.015"):$locale.t("ui.artwork-network-settings.016")} {$locale.number(count)}/{$locale.number(total)} {$locale.t("ui.artwork-network-settings.017")}</span>
          <span class="art-count">{$locale.t("ui.artwork-network-settings.018")} <b>{$locale.number(found)}</b></span>
          <span class="art-count">{$locale.t("ui.artwork-network-settings.019")} <b>{$locale.number(missing)}</b></span>
          <span class="art-count">{$locale.t("ui.app.032")} <b>{$locale.number(ambiguous)}</b></span>
          <span class="art-count" class:art-count-error={failures>0}>{$locale.t("ui.artwork-network-settings.020")} <b>{$locale.number(failures)}</b></span>
          <span class="art-count">{$locale.t("ui.artwork-network-settings.021")} <b>{$locale.number(deferred)}</b></span>
        {/if}
      {:else}<span>{$locale.t("ui.artwork-network-settings.022")}</span>{/if}
    </div>
    {#if pause||checkError}
      <div class="art-pause" role="status">
        <Icon name="info" size={18}/>
        <div class="art-pause-copy">
          <strong>{$locale.t("ui.artwork-network-settings.023")}</strong>
          <p>{$locale.read((pause?pauseDescription(pause):checkError))}</p>
          {#if pause}<p class="art-pause-time">{#if remaining>0}{$locale.t("ui.artwork-network-settings.024")}{$locale.read((pauseTime(pause.retryAt)))}{$locale.t("ui.artwork-network-settings.025")} {$locale.read(waitClock(remaining))}）{:else}{$locale.t("ui.artwork-network-settings.026")}{/if}</p>{/if}
          <p class="subtle">{$locale.t("ui.artwork-network-settings.027")}</p>
          {#if activePage}<div class="art-pause-actions">
            <button class="outline-button compact" disabled={!canRetry} onclick={onRetry}>{resuming?$locale.t("ui.app.113"):$locale.t("ui.app.016")}</button>
            <button class="text-button compact" disabled={resuming||busy} onclick={()=>onWide(!wide)}>{wide?$locale.t("ui.artwork-network-settings.028"):$locale.t("ui.artwork-network-settings.029")}</button>
          </div>{/if}
        </div>
      </div>
    {:else if activePage&&(failures>0||deferred>0)}
      <button class="text-button compact" disabled={!canRetry} onclick={onRetry}>{$locale.t("ui.app.016")}</button>
    {/if}
    <details class="art-network-info"><summary>{$locale.t("ui.artwork-network-settings.030")}</summary><p>{$locale.t("ui.artwork-network-settings.031")}</p></details>
  {/if}
  {#if error}<p class="error-text" role="alert">{$locale.text(error)}</p>{/if}
</section>
