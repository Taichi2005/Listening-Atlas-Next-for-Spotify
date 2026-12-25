<script lang="ts">
  export let name: string;
  export let size = 20;
  const paths: Record<string, string> = {
    logo: 'M3 12L12 3l9 9-9 9-9-9ZM3 12h18M12 3v18M6.5 8.5l11 7M17.5 8.5l-11 7',
    overview: 'M3 3h8v8H3zM15 3h6v12h-6zM3 15h8v6H3zM15 19h6v2h-6z',
    rank: 'M4 21V11h4v10M10 21V4h4v17M16 21v-7h4v7M2 21h20',
    history: 'M3 11a9 9 0 1 1 3 7M3 4v7h7M12 7v5l4 2',
    library: 'M4 4h3v16H4zM10 4h3v16h-3zM16 4l4-1 4 16-4 1z',
    list: 'M4 5h16M4 11h16M4 17h9M17 16v5M14.5 18.5h5',
    wrapped: 'M12 2l2.7 6.3L21 11l-6.3 2.7L12 20l-2.7-6.3L3 11l6.3-2.7L12 2ZM20 17v5M17.5 19.5h5',
    discover: 'M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20ZM15.5 8.5l-2 5-5 2 2-5 5-2Z',
    technical: 'M3 12h4l3-8 4 16 3-8h4',
    search: 'M11 3a8 8 0 1 0 0 16 8 8 0 0 0 0-16ZM17 17l5 5',
    import: 'M12 3v12M7 10l5 5 5-5M4 17v4h16v-4',
    chevron: 'M9 5l7 7-7 7',
    down: 'M5 9l7 7 7-7',
    left: 'M15 5l-7 7 7 7',
    plus: 'M12 5v14M5 12h14',
    close: 'M6 6l12 12M6 18 18 6',
    sun: 'M12 7a5 5 0 1 1 0 10 5 5 0 0 1 0-10ZM12 2v2M12 20v2M2 12h2M20 12h2M5 5l2 2M17 17l2 2M5 19l2-2M17 7l2-2',
    moon: 'M20 15A9 9 0 0 1 9 4a9 9 0 1 0 11 11Z',
    system: 'M3 4h18v13H3zM8 21h8M12 17v4',
    folder: 'M3 6h7l2 3h9v11H3z',
    shield: 'M12 2l9 4v6c0 5-5 9-9 10-4-1-9-5-9-10V6l9-4ZM8 12l3 3 5-6',
    external: 'M14 4h6v6M20 4l-9 9M10 4H4v16h16v-6',
    spotify: 'M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20ZM6.5 9.1c4.2-1.4 8.1-.8 11.1 1M7.2 12.4c3.6-1.1 6.8-.5 9.2.9M8 15.6c2.7-.8 5.2-.3 7 0.8',
    check: 'M4 12l5 5L20 6',
    info: 'M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20ZM12 11v6M12 7v.5',
    star: 'M12 3l2.8 5.8 6.4.9-4.6 4.5 1.1 6.4-5.7-3-5.7 3 1.1-6.4L3 9.7l6.2-.9L12 3Z',
    music: 'M9 18V5l12-2v13M9 8l12-2M9 18a3 3 0 1 1-3-3c1.6 0 3 1.3 3 3ZM21 16a3 3 0 1 1-3-3c1.6 0 3 1.3 3 3Z',
    rhythm:'M3 12h18M6 5v14M12 3v18M18 7v10',
    compare:'M3 7h18M7 3L3 7l4 4M21 17H3M17 13l4 4-4 4',
    return:'M4 11a8 8 0 1 1 2 7M4 4v7h7M12 8v5l3 2',
    mix:'M3 6h4l10 12h4M17 14l4 4-4 4M3 18h4l10-12h4M17 2l4 4-4 4',
    studio:'M3 3h18v18H3zM7 16l4-5 3 3 3-4 4 6M8 7h.5',
    download:'M12 3v12M7 10l5 5 5-5M4 18v3h16v-3',
    refresh:'M20 10a8 8 0 0 0-14-4L3 9M3 3v6h6M4 14a8 8 0 0 0 14 4l3-3M21 21v-6h-6'
  };
</script>
<svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"><path d={paths[name] ?? paths.info}/></svg>

