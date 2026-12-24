<script lang="ts">
  import Icon from './Icon.svelte';
  export let icon = 'folder';
  export let title: string;
  export let text: string;
</script>
<div class="empty">
  <span class="empty-icon"><Icon name={icon} size={30}/></span>
  <h2>{title}</h2><p>{text}</p><slot />
</div>

