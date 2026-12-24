<script lang="ts">
  import {version} from '../../package.json';
  import Icon from './Icon.svelte';
  import {views,type View} from './model';
  export let current: View;
  export let onNavigate: (view:View)=>void;
</script>
<aside class="sidebar">
  <a class="brand" href="#main" aria-label="Listening Atlas、内容へ移動">
    <span class="brand-symbol"><Icon name="logo" size={25}/></span>
    <span class="brand-type"><strong>Listening<span> Atlas</span></strong><small>PERSONAL MUSIC ARCHIVE</small></span>
  </a>
  <nav aria-label="メインナビゲーション">
    {#each ['分析','コレクション','掘り下げ'] as group}
      <div class="nav-group"><div class="nav-caption">{group}</div>
        {#each views.filter(v=>v.group===group) as item}
          <button class="nav-link" class:active={current===item.id} aria-current={current===item.id?'page':undefined} onclick={()=>onNavigate(item.id)}>
            <Icon name={item.icon} size={19}/><span>{item.label}</span>{#if current===item.id}<span class="nav-dot"></span>{/if}
          </button>
        {/each}
      </div>
    {/each}
  </nav>
  <div class="sidebar-footer">
    <div class="privacy-indicator"><span class="status-dot"></span> 端末内で分析</div>
    <span>オンライン画像は任意・自動再生なし</span>
    <span class="version">ATLAS NEXT / v{version}</span>
  </div>
</aside>



