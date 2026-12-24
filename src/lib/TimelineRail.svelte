<script lang="ts">
  import {locale,message as messageKey,setLanguage,languageOptions} from "./i18n";

  import {onMount} from 'svelte';
  import {init,use,type EChartsType} from 'echarts/core';
  import {BarChart} from 'echarts/charts';
  import {GridComponent,DataZoomComponent,AriaComponent} from 'echarts/components';
  import {SVGRenderer} from 'echarts/renderers';
  import {dayEpoch,DAY,percentages,fromPercentages,equalRange,validRange,type Bucket,type DayRange} from './timeline';
  use([BarChart,GridComponent,DataZoomComponent,AriaComponent,SVGRenderer]);
  export let rail:Bucket[];
  export let domain:DayRange;
  export let range:DayRange;
  export let dark=false;
  export let onRange:(range:DayRange)=>void;
  let el:HTMLDivElement;
  let chart:EChartsType|undefined;
  let ready=false;
  let changing=false;
  let fingerprint='';
  function render(data:Bucket[],whole:DayRange,selected:DayRange,night:boolean,visible:boolean){
    if(!chart||!visible||!validRange(whole)||!validRange(selected))return;
    const [start,end]=percentages(whole,selected);
    const signature=JSON.stringify([whole,night,$locale.code,data.map(r=>[r.key,r.from,r.to,r.ms,r.status])]);
    if(fingerprint===signature){
      const raw=(chart.getOption().dataZoom as any[])?.find(z=>z.id==='atlas-slider');
      if(typeof raw?.start==='number'&&typeof raw?.end==='number'&&equalRange(fromPercentages(whole,raw.start,raw.end),selected))return;
      changing=true;
      chart.dispatchAction({type:'dataZoom',dataZoomId:'atlas-slider',start,end},{silent:true});
      changing=false;
      return;
    }
    fingerprint=signature;
    const accent=night?'#82dcb7':'#167a61',grid=night?'#34454d':'#dbe4e1',muted=night?'#aabcc2':'#52656a';
    changing=true;
    chart.setOption({
      useUTC:true,animation:false,
      // The full-domain bars use axis 0 and are never zoomed. Axis 1 is an
      // invisible copy used exclusively by the slider/data shadow and inside zoom.
      grid:[{left:9,right:9,top:5,bottom:43},{left:9,right:9,top:5,bottom:43}],
      xAxis:[0,1].map(gridIndex=>({gridIndex,type:'time',min:dayEpoch(whole.from),max:dayEpoch(whole.to)+DAY,show:false})),
      yAxis:[0,1].map(gridIndex=>({gridIndex,type:'value',show:false,min:0})),
      series:[{type:'bar',xAxisIndex:0,yAxisIndex:0,silent:true,itemStyle:{color:accent,opacity:.5,borderRadius:[2,2,0,0]},barMaxWidth:20,
        data:data.map(r=>[(dayEpoch(r.from)+dayEpoch(r.to)+DAY)/2,typeof r.ms==='number'?r.ms:null])},
        {type:'bar',xAxisIndex:1,yAxisIndex:1,silent:true,itemStyle:{opacity:0},emphasis:{disabled:true},data:data.map(r=>[(dayEpoch(r.from)+dayEpoch(r.to)+DAY)/2,typeof r.ms==='number'?r.ms:null])}],
      aria:{enabled:true,description:$locale.t("ui.timeline-rail.001")},
      dataZoom:[
        {id:'atlas-slider',type:'slider',xAxisIndex:1,start,end,filterMode:'none',height:28,bottom:4,left:10,right:10,
          backgroundColor:grid,borderColor:grid,fillerColor:night?'rgba(130,220,183,.22)':'rgba(22,122,97,.14)',
          handleStyle:{color:accent,borderColor:accent},moveHandleStyle:{color:accent},textStyle:{color:muted},
          showDetail:false,showDataShadow:true,realtime:false,brushSelect:true},
        {id:'atlas-inside',type:'inside',xAxisIndex:1,start,end,filterMode:'none',zoomOnMouseWheel:'ctrl',moveOnMouseWheel:false,moveOnMouseMove:true}
      ]
    },{notMerge:true,silent:true});
    changing=false;
  }
  onMount(()=>{
    chart=init(el,undefined,{renderer:'svg'});
    const observer=new ResizeObserver(()=>chart?.resize());observer.observe(el);
    chart.on('datazoom',(evt:any)=>{
      if(changing||!validRange(domain))return;
      const event=evt?.batch?.[0]??evt;
      const raw=(chart?.getOption().dataZoom as any[])?.find(x=>x.id==='atlas-slider');
      const start=typeof raw?.start==='number'?raw.start:event?.start;
      const end=typeof raw?.end==='number'?raw.end:event?.end;
      if(typeof start!=='number'||typeof end!=='number'||!Number.isFinite(start)||!Number.isFinite(end))return;
      const next=fromPercentages(domain,start,end);
      onRange(next);
    });
    ready=true;
    return()=>{observer.disconnect();chart?.dispose();chart=undefined;};
  });
  $: {$locale.code;render(rail,domain,range,dark,ready);}
</script>
<div class="timeline-rail" aria-label={$locale.t("ui.timeline-rail.002")}>
  <div class="rail-label"><strong>{$locale.t("ui.timeline-rail.003")}</strong><span>{$locale.t("ui.timeline-rail.004")}</span></div>
  <div class="rail-chart" bind:this={el} role="img" aria-label={$locale.t("ui.timeline-rail.005")}></div>
  <div class="rail-dates"><span>{$locale.date(domain.from)}</span><span>{$locale.date(domain.to)}</span></div>
</div>

