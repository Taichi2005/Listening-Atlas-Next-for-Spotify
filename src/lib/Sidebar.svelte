<script lang="ts">
  import {locale,message as messageKey,setLanguage,languageOptions} from "./i18n";

  import {version} from '../../package.json';
  import Icon from './Icon.svelte';
  import {getViews,type View} from './model';
  export let current: View;
  export let onNavigate: (view:View)=>void;
</script>
<aside class="sidebar">
  <a class="brand" href="#main" aria-label={$locale.t("ui.sidebar.001")}>
    <span class="brand-symbol"><Icon name="logo" size={25}/></span>
    <span class="brand-type"><strong>Listening<span> Atlas</span></strong><small>{$locale.t("ui.brand.archive")}</small></span>
  </a>
  <nav aria-label={$locale.t("ui.sidebar.002")}>
    {#each [$locale.t("ui.model.009"),$locale.t("ui.model.016"),$locale.t("ui.model.022"),$locale.t("ui.next.nav.create")] as group}
      <div class="nav-group"><div class="nav-caption">{group}</div>
        {#each getViews($locale).filter(v=>v.group===group) as item}
          <button class="nav-link" class:active={current===item.id} aria-current={current===item.id?'page':undefined} onclick={()=>onNavigate(item.id)}>
            <Icon name={item.icon} size={19}/><span>{item.label}</span>{#if current===item.id}<span class="nav-dot"></span>{/if}
          </button>
        {/each}
      </div>
    {/each}
  </nav>
  <div class="sidebar-footer">
    <div class="privacy-indicator"><span class="status-dot"></span> {$locale.t("ui.sidebar.003")}</div>
    <span>{$locale.t("ui.sidebar.004")}</span>
    <span class="version">ATLAS NEXT / v{version}</span>
  </div>
</aside>



