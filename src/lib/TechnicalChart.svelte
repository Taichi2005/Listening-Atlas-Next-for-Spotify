<script lang="ts">
  import {onMount} from 'svelte';
  import {init,use,type EChartsType} from 'echarts/core';
  import {BarChart,LineChart} from 'echarts/charts';
  import {GridComponent,TooltipComponent,LegendComponent,AriaComponent} from 'echarts/components';
  import {SVGRenderer} from 'echarts/renderers';
  import {number} from './model';
  import {technicalValue,pointText,type TechnicalChartSpec,type TechnicalPoint} from './technical';
  use([BarChart,LineChart,GridComponent,TooltipComponent,LegendComponent,AriaComponent,SVGRenderer]);
  export let spec:TechnicalChartSpec;
  export let dark=false;
  let el:HTMLDivElement;
  let chart:EChartsType|undefined;
  let ready=false;
  let open=false;
  $: plotted=spec.series.some(s=>s.points.some(p=>typeof p.value==='number'&&Number.isFinite(p.value)));
  function render(s:TechnicalChartSpec,night:boolean,visible:boolean){
    if(!chart||!visible)return;
    const fg=night?'#aebac6':'#586772',grid=night?'#35454f':'#dce5e3';
    const palette=night?['#82dcb7','#9cbef4','#ffd58f','#d1adf5']:['#167a61','#275ca1','#a05a14','#6f448e'];
    const labels=[...new Set(s.series.flatMap(x=>x.points.map(p=>p.label)))];
    const indices=s.series.map(x=>new Map(x.points.map(p=>[p.label,p])));
    const legend=s.series.length>1;
    chart.setOption({
      animation:false,color:palette,aria:{enabled:true,decal:{show:true},description:s.title+'。値と観測数は下の数値表にあります。'},
      grid:{top:legend?52:32,left:9,right:12,bottom:16,containLabel:true},
      legend:legend?{top:0,left:0,textStyle:{color:fg},type:'scroll',itemWidth:14,itemHeight:9}:undefined,
      tooltip:{trigger:'axis',renderMode:'richText',confine:true,backgroundColor:night?'#1c2b34':'#fff',borderColor:grid,textStyle:{color:night?'#e3ecee':'#152c32'},
        formatter:(params:any)=>{const values=Array.isArray(params)?params:[params];const index=values[0]?.dataIndex;const label=labels[index];return label?values.map(p=>{const point=indices[p.seriesIndex]?.get(label);return point?pointText(s.series[p.seriesIndex].label,point,s.unit):'';}).filter(Boolean).join('\n\n'):'';}},
      xAxis:{type:'category',data:labels,axisTick:{show:false},axisLine:{lineStyle:{color:grid}},axisLabel:{color:fg,hideOverlap:true,overflow:'truncate',width:labels.length>9?55:92}},
      yAxis:{type:'value',min:0,splitNumber:4,name:s.unit,nameTextStyle:{color:fg},axisLabel:{color:fg,formatter:(v:number)=>number(v)},splitLine:{lineStyle:{color:grid,type:'dashed'}}},
      series:s.series.map((series,i)=>({name:series.label,type:s.kind,connectNulls:false,showSymbol:s.kind==='line',symbol:['circle','diamond','triangle','rect'][i%4],symbolSize:6,
        data:labels.map(label=>{const p=indices[i].get(label);return typeof p?.value==='number'&&Number.isFinite(p.value)?p.value:null;}),
        lineStyle:{type:(['solid','dashed','dotted'] as const)[i%3],width:2},barMaxWidth:30,itemStyle:{color:palette[i%palette.length],borderRadius:s.kind==='bar'?[4,4,0,0]:0}}))
    },{notMerge:true,silent:true});
  }
  onMount(()=>{
    chart=init(el,undefined,{renderer:'svg'});const observer=new ResizeObserver(()=>chart?.resize());observer.observe(el);ready=true;
    return()=>{observer.disconnect();chart?.dispose();chart=undefined;};
  });
  $: render(spec,dark,ready);
</script>
<article class="panel tech-chart-card" aria-label={spec.title}>
  <div class="chart-head"><span class="eyebrow">TECH / 観測チャート</span><h2>{spec.title}</h2><span class="subtle">単位：{spec.unit||'なし'} · 欠測は空白</span></div>
  {#if spec.range}<p class="subtle">{spec.range.from} ～ {spec.range.to} · {number(spec.range.shownPeriods)} / {number(spec.range.totalPeriods)} 期間</p>{/if}
  {#if spec.observedRange?.observedFrom}<p class="subtle">元イベントの観測範囲（JST）：{spec.observedRange.observedFrom} ～ {spec.observedRange.observedTo??'—'}</p>{/if}
  {#if spec.truncated}<span class="chip">直近の表示範囲に限定</span>{/if}
  <div class="technical-plot" bind:this={el} role="img" aria-label={spec.title+'。数値・観測数は下の表で確認できます。'}></div>
  {#if !plotted}<p class="subtle">数値を観測できた記録がありません。欠測は0にしていません。</p>{/if}
  {#if spec.note}<p class="subtle tech-chart-note">{spec.note}</p>{/if}
  <details class="tech-values" bind:open><summary>グラフの数値・観測母数</summary>
    {#if open}
      <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      <div class="table-scroll tech-value-table" tabindex="0" role="region" aria-label={spec.title+'の全系列値と観測母数'}>
        <table><thead><tr><th scope="col">系列</th><th scope="col">期間・分類</th><th scope="col" class="num">値</th><th scope="col" class="num">観測数</th><th scope="col" class="num">対象数</th><th scope="col" class="num">欠測</th><th scope="col" class="num">最小</th><th scope="col" class="num">最大</th><th scope="col">根拠イベント</th></tr></thead>
        <tbody>{#each spec.series as series}{#each series.points as point}<tr><td>{series.label}</td><td>{point.label}</td><td class="num">{technicalValue(point.value,spec.unit)}</td><td class="num">{number(point.observed)}</td><td class="num">{number(point.eligible)}</td><td class="num">{number(point.missing)}</td><td class="num">{technicalValue(point.min,spec.unit)}</td><td class="num">{technicalValue(point.max,spec.unit)}</td><td>{point.source??'—'}</td></tr>{/each}{/each}</tbody></table>
      </div>
    {/if}
  </details>
</article>

