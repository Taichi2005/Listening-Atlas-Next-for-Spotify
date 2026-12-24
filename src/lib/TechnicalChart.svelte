<script lang="ts">
  import {locale,message as messageKey,setLanguage,languageOptions} from "./i18n";

  import {onMount} from 'svelte';
  import {init,use,type EChartsType} from 'echarts/core';
  import {BarChart,LineChart} from 'echarts/charts';
  import {GridComponent,TooltipComponent,LegendComponent,AriaComponent,DataZoomComponent} from 'echarts/components';
  import {SVGRenderer} from 'echarts/renderers';
  import {number} from './model';
  import {technicalValue,pointText,type TechnicalChartSpec,type TechnicalPoint} from './technical';
  use([BarChart,LineChart,GridComponent,TooltipComponent,LegendComponent,AriaComponent,DataZoomComponent,SVGRenderer]);
  export let spec:TechnicalChartSpec;
  export let dark=false;
  export let compact=false;
  let el:HTMLDivElement,chart:EChartsType|undefined;
  let ready=false,open=false,selection='';
  let activeId='';
  const pointKey=(p:TechnicalPoint)=>p.labelKey?JSON.stringify([p.labelKey,p.labelParams??{}]):p.label;
  const labelsFor=(s:TechnicalChartSpec)=>[...new Set(s.series.flatMap(x=>x.points.map(pointKey)))];
  const labelFor=(s:TechnicalChartSpec,k:string)=>s.series.flatMap(x=>x.points).find(p=>pointKey(p)===k)?.label??k;
  $: labels=labelsFor(spec);
  $: if(spec.id!==activeId||!labels.includes(selection)){activeId=spec.id;selection=labels.at(-1)??'';}
  $: plotted=spec.series.some(s=>s.points.some(p=>typeof p.value==='number'&&Number.isFinite(p.value)));
  $: chosen=spec.series.map(s=>({key:s.key,label:s.label,point:s.points.find(p=>pointKey(p)===selection)})).filter(x=>x.point);
  $: topChosen=chosen.filter(x=>typeof x.point?.value==='number'&&(spec.kind!=='stacked100'||(x.key!=='missing'&&Number(x.point?.count??0)>0))).slice().sort((a,b)=>Number(b.point?.count??b.point?.value)-Number(a.point?.count??a.point?.value)).slice(0,2);
  const paletteLight=['#167a61','#275ca1','#a05a14','#6f448e','#b54c4c','#358a92','#877628','#516bb7'];
  const paletteDark=['#82dcb7','#9cbef4','#ffd58f','#d1adf5','#ff9f9f','#8edce5','#ddcc87','#adb8f5'];
  function color(key:string,i:number,night:boolean){
    if(key==='missing')return night?'#8a9698':'#9ba7a8';
    if(key==='other')return night?'#a6a1b6':'#746c83';
    const hashed=Array.from(key).reduce((v,c)=>(v*31+c.charCodeAt(0))>>>0,0);return (night?paletteDark:paletteLight)[hashed%8];
  }
  function render(s:TechnicalChartSpec,night:boolean,visible:boolean,selected:string){
    if(!chart||!visible)return;
    const fg=night?'#aebac6':'#586772',grid=night?'#35454f':'#dce5e3';
    const labels=labelsFor(s),indices=s.series.map(x=>new Map(x.points.map(p=>[pointKey(p),p])));
    const legend=s.series.length>1, zoom=labels.length>24, stacked=s.kind==='stacked100';
    const old=(chart.getOption()?.dataZoom as any[])?.[0], preserve=activeId===s.id&&typeof old?.start==='number';
    chart.setOption({
      animation:false,color:s.series.map((x,i)=>color(x.key,i,night)),aria:{enabled:true,decal:{show:true},description:s.title+$locale.t("ui.technical-chart.001")},
      grid:{top:legend?58:36,left:16,right:18,bottom:zoom?56:18,containLabel:true},
      legend:legend?{top:0,left:0,textStyle:{color:fg},type:'scroll',selectedMode:stacked?false:undefined,itemWidth:17,itemHeight:10}:undefined,
      tooltip:{trigger:'axis',renderMode:'richText',confine:true,backgroundColor:night?'#1c2b34':'#fff',borderColor:grid,textStyle:{color:night?'#e3ecee':'#152c32'},
        formatter:(params:any)=>{const values=Array.isArray(params)?params:[params];const index=values[0]?.dataIndex;const label=labels[index];return label?values.map(p=>{const point=indices[p.seriesIndex]?.get(label);return point?pointText(s.series[p.seriesIndex].label,point,s.unit):'';}).filter(Boolean).join('\n\n'):'';}},
      xAxis:{type:'category',data:labels,triggerEvent:true,axisTick:{show:false},axisLine:{lineStyle:{color:grid}},axisLabel:{color:fg,hideOverlap:true,formatter:(v:string)=>$locale.date(labelFor(s,v)),overflow:'truncate',width:labels.length>9?65:120}},
      yAxis:{type:'value',min:0,max:stacked||s.unit==='%'?100:undefined,splitNumber:4,name:s.unit,nameTextStyle:{color:fg},axisLabel:{color:fg,formatter:(v:number)=>number(v)+(s.unit==='%'?'%':'')},splitLine:{lineStyle:{color:grid,type:'dashed'}}},
      dataZoom:zoom?[{type:'slider',xAxisIndex:0,bottom:5,height:22,start:preserve?old.start:0,end:preserve?old.end:100,realtime:false,filterMode:'none',textStyle:{color:fg},borderColor:grid},{type:'inside',xAxisIndex:0,zoomOnMouseWheel:'ctrl',moveOnMouseWheel:false,filterMode:'none'}]:[],
      series:s.series.map((series,i)=>({name:series.label,type:s.kind==='line'?'line':'bar',stack:stacked?'composition':undefined,connectNulls:false,showSymbol:s.kind==='line',symbol:['circle','diamond','triangle','rect'][i%4],symbolSize:7,
        data:labels.map(label=>{const p=indices[i].get(label);return typeof p?.value==='number'&&Number.isFinite(p.value)?p.value:null;}),
        lineStyle:{type:(['solid','dashed','dotted'] as const)[i%3],width:2.5},barMaxWidth:stacked?56:44,itemStyle:{color:color(series.key,i,night),borderRadius:s.kind==='bar'?[4,4,0,0]:0}}))
    },{notMerge:true,silent:true});
  }
  onMount(()=>{
    chart=init(el,undefined,{renderer:'svg'});const observer=new ResizeObserver(()=>chart?.resize());observer.observe(el);ready=true;
    chart.on('click',(p:any)=>{const next=p.componentType==='xAxis'?String(p.value??''):labelsFor(spec)[p.dataIndex];if(next&&labelsFor(spec).includes(next))selection=next;});
    return()=>{observer.disconnect();chart?.dispose();chart=undefined;};
  });
  $: {$locale.code;render(spec,dark,ready,'');}
</script>
<article class="panel tech-chart-card" class:compact-chart={compact} aria-label={spec.title}>
  <div class="chart-head"><span class="eyebrow">{$locale.t("ui.technical-chart.002")}</span><h2>{spec.title}</h2><span class="subtle">{$locale.t("ui.technical-chart.003")}{spec.unit||$locale.t("ui.technical-chart.004")} · {spec.kind==='stacked100'?$locale.t("ui.technical-chart.005"):$locale.t("ui.technical-chart.006")}</span></div>
  <div class="tech-chart-coverage">{#if spec.range}<span>{$locale.t("ui.technical-chart.007")}{$locale.date(spec.range.from)} ～ {$locale.date(spec.range.to)} · {$locale.read((number(spec.range.shownPeriods)))} / {$locale.read((number(spec.range.totalPeriods)))} {$locale.t("ui.app.102")}</span>{/if}{#if spec.observedRange?.observedFrom}<span>{$locale.t("ui.technical-chart.008")}{$locale.date(spec.observedRange.observedFrom)} ～ {spec.observedRange.observedTo?$locale.date(spec.observedRange.observedTo):'—'}（JST）</span>{/if}{#if spec.truncated}<span class="chip">{$locale.t("ui.technical-chart.009")}</span>{/if}</div>
  {#if spec.summary}<div class="tech-summary-mini" aria-label={$locale.t("ui.technical-chart.010")}><div><span>{$locale.t("ui.technical-chart.011")}</span><strong>{$locale.read((number(spec.summary.eligible)))}</strong></div><div><span>{$locale.t("ui.technical-chart.012")}</span><strong>{$locale.read((number(spec.summary.observed)))}</strong></div><div><span>{$locale.t("ui.technical-chart.013")}</span><strong>{$locale.read((number(spec.summary.missing)))}</strong></div>{#if spec.summary.top?.[0]}<div><span>{$locale.t("ui.technical-chart.014")}</span><strong>{spec.summary.top[0].label}</strong></div>{/if}</div>{/if}
  <div class="technical-plot" bind:this={el} role="img" aria-label={spec.title+$locale.t("ui.technical-chart.015")}></div>
  {#if !plotted}<p class="subtle">{$locale.t("ui.technical-chart.016")}</p>{/if}
  {#if labels.length}<section class="tech-selected"><div class="tech-selected-head"><h3>{$locale.t("ui.technical-chart.017")}</h3><label>{$locale.t("ui.technical-chart.018")}<select aria-label={$locale.t("ui.technical-chart.019")} bind:value={selection}>{#each labels as label}<option value={label}>{$locale.date(labelFor(spec,label))}</option>{/each}</select></label></div>
    {#if spec.kind==='stacked100'&&chosen[0]?.point}<p class="subtle">{$locale.t("ui.technical-chart.020")} {$locale.read((number(chosen[0].point.eligible)))} {$locale.t("ui.technical-chart.021")} {$locale.read((number(chosen[0].point.observed)))} {$locale.t("ui.technical-chart.022")} {$locale.read((number(chosen[0].point.missing)))} {$locale.t("ui.technical-chart.023")}</p>{/if}
    <div class="tech-selected-grid">{#each topChosen as item}{#if item.point}<div><span>{item.label}</span><strong>{$locale.read((technicalValue(item.point.value,spec.unit)))}</strong><small>{$locale.read((item.point.count!=null?number(item.point.count)+' / ':number(item.point.observed)+' / '))}{$locale.read((number(item.point.eligible)))} {$locale.t("ui.app.169")}{item.point.source?' · '+item.point.source:''}</small></div>{/if}{/each}</div>
    {#if !topChosen.length}<p class="subtle">{$locale.t("ui.technical-chart.024")}</p>{/if}
  </section>{/if}
  {#if spec.comparison}<div class="tech-compare"><strong>{$locale.t("ui.technical-chart.025")} {$locale.read((number(spec.comparison.paired)))} / {$locale.read((number(spec.comparison.eligible)))} {$locale.t("ui.app.169")}</strong><p>{$locale.t("ui.technical-chart.026")} {$locale.read((number(spec.comparison.equal)))} {$locale.t("ui.technical-chart.027")} {$locale.read((number(spec.comparison.lower)))} {$locale.t("ui.technical-chart.028")} {$locale.read((number(spec.comparison.higher)))} {$locale.t("ui.technical-chart.029")} {$locale.read((number(spec.comparison.missing)))}</p></div>{/if}
  {#if spec.note}<p class="subtle tech-chart-note">{spec.note}</p>{/if}
  <details class="tech-values" bind:open><summary>{$locale.t("ui.technical-chart.030")}</summary>
  {#if open}
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class="table-scroll tech-value-table" role="region" aria-label={spec.title+$locale.t("ui.technical-chart.031")} tabindex="0"><table><thead><tr><th>{$locale.t("ui.technical-chart.032")}</th><th>{$locale.t("ui.technical-chart.033")}</th><th class="num">{$locale.t("ui.technical-chart.034")}</th><th class="num">{$locale.t("ui.technical-chart.035")}</th><th class="num">{$locale.t("ui.technical-chart.036")}</th><th class="num">{$locale.t("ui.technical-chart.037")}</th><th class="num">{$locale.t("ui.technical-chart.038")}</th><th class="num">{$locale.t("ui.technical-chart.039")}</th><th class="num">{$locale.t("ui.technical-chart.040")}</th><th>{$locale.t("ui.technical-chart.041")}</th></tr></thead><tbody>{#each spec.series as series}{#each series.points as point}<tr class:selected-point={point.label===selection}><td>{series.label}</td><td>{$locale.date(point.label)}</td><td class="num">{$locale.read((technicalValue(point.value,spec.unit)))}</td><td class="num">{$locale.read((point.count==null?'—':number(point.count)))}</td><td class="num">{$locale.read((number(point.observed)))}</td><td class="num">{$locale.read((number(point.eligible)))}</td><td class="num">{$locale.read((number(point.missing)))}</td><td class="num">{$locale.read((technicalValue(point.min,spec.unit)))}</td><td class="num">{$locale.read((technicalValue(point.max,spec.unit)))}</td><td>{point.source??'—'}</td></tr>{/each}{/each}</tbody></table></div>{/if}</details>
</article>
