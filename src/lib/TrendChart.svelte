<script lang="ts">
  import {onMount} from 'svelte';
  import {init, use, type EChartsType} from 'echarts/core';
  import {BarChart, LineChart} from 'echarts/charts';
  import {GridComponent, TooltipComponent, LegendComponent, AriaComponent} from 'echarts/components';
  import {SVGRenderer} from 'echarts/renderers';
  import {type Column, type Row, duration, number} from './model';
  use([BarChart, LineChart, GridComponent, TooltipComponent, LegendComponent, AriaComponent, SVGRenderer]);
  export let rows: Row[];
  export let columns: Column[];
  export let dark = false;
  export let title = '時系列';
  export let technical = false;
  let el: HTMLDivElement;
  let chart: EChartsType | undefined;
  let ready = false;
  let plotted = false;
  let chartMetric = '';
  function render(data: Row[], keys: Column[], night: boolean, tech: boolean, visible: boolean) {
    if (!chart || !visible) return;
    const key = keys.find(c => /month|period|date|year|day|timeBucket|bucket|interval/i.test(c.key)) ?? keys[0];
    const value = keys.find(c=>c.key===(tech?'mean':'ms'));
    plotted = !!value && !!key && data.some(r=>typeof r[value.key]==='number');
    chartMetric = value?.label ?? '';
    if (!plotted || !value || !key) { chart.clear(); return; }
    const sorted = data.slice().sort((a,b)=>String(a[key.key] ?? '').localeCompare(String(b[key.key] ?? '')));
    const points: Row[] = [];
    let previousMonth = '';
    for (const r of sorted) {
      const month=String(r[key.key]??'');
      if (/^\d{4}-\d{2}$/.test(month) && previousMonth) {
        const dt=new Date(previousMonth+'-01T00:00:00Z');
        for(let n=0;n<2400;n++){
          dt.setUTCMonth(dt.getUTCMonth()+1);
          const gap=dt.toISOString().slice(0,7);
          if(gap>=month)break;
          points.push({[key.key]:gap,[value.key]:null});
        }
      }
      points.push(r);
      previousMonth=/^\d{4}-\d{2}$/.test(month)?month:'';
    }
    const unit = tech ? String(data.find(r=>typeof r.unit==='string')?.unit??'') : '';
    const isDuration = value.format === 'duration' || value.format === 'ms';
    const hours = isDuration && data.some(r=>typeof r[value.key]==='number'&&Number(r[value.key])>=3600000);
    const fg = night ? '#aebac6' : '#586772';
    const accent = night ? '#82dcb7' : '#167a61';
    const grid = night ? '#35454f' : '#dce5e3';
    chart.setOption({
      animation: false,
      aria: {enabled:true, decal:{show:true}},
      grid:{top:22,left:12,right:22,bottom:12,containLabel:true},
      tooltip: {trigger:'axis', confine:true, backgroundColor:night?'#1c2b34':'#ffffff', borderColor:grid, textStyle:{color:night?'#e3ecee':'#152c32'},
        valueFormatter:(v:any)=>typeof v!=='number'?'不明':isDuration?duration(v):number(v)+(unit?' '+unit:'')},
      xAxis: {type:'category',data:points.map(r=>String(r[key.key]??'不明')),axisTick:{show:false},axisLine:{lineStyle:{color:grid}},axisLabel:{color:fg,hideOverlap:true}},
      yAxis: {type:'value',min:0,splitNumber:4,name:isDuration?(hours?'時間':'分'):unit,nameTextStyle:{color:fg},axisLabel:{color:fg,formatter:(v:number)=>isDuration?number(v/(hours?3600000:60000)):number(v)},splitLine:{lineStyle:{color:grid,type:'dashed'}}},
      series: [{name:value.label,type:tech?'line':'bar',data:points.map(r=>typeof r[value.key]==='number'?r[value.key]:null),itemStyle:{color:accent,borderRadius:tech?0:[4,4,0,0]},lineStyle:{width:3},showSymbol:tech,connectNulls:false,barMaxWidth:34}]
    }, {notMerge:true});
  }
  onMount(()=>{
    chart=init(el,undefined,{renderer:'svg'});
    const observer=new ResizeObserver(()=>chart?.resize());
    observer.observe(el); ready=true;
    return ()=>{observer.disconnect();chart?.dispose();chart=undefined;};
  });
  $: render(rows,columns,dark,technical,ready);
</script>
<div class="trend-wrap">
  <div class="chart-head"><span class="eyebrow">TREND / 時系列</span><h2>{title}</h2><span class="subtle">{chartMetric} · 現在のページ範囲（欠測は空白）</span></div>
  <div class="chart" class:unplotted={!plotted} bind:this={el} role="img" aria-label={title + '。正確な値は下の表に表示されています。'}></div>
  {#if !plotted}<p class="subtle chart-placeholder">表示できる数値がありません。未計測の値は 0 として描きません。</p>{/if}
</div>

