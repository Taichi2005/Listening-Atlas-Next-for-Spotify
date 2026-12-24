<script lang="ts">
  import {onMount} from 'svelte';
  import {init,use,type EChartsType} from 'echarts/core';
  import {BarChart} from 'echarts/charts';
  import {GridComponent,TooltipComponent,AriaComponent} from 'echarts/components';
  import {SVGRenderer} from 'echarts/renderers';
  import {duration,number} from './model';
  import {grainLabel,bucketLines,type Bucket,type ResolvedGrain} from './timeline';
  use([BarChart,GridComponent,TooltipComponent,AriaComponent,SVGRenderer]);
  export let rows:Bucket[];
  export let grain:ResolvedGrain;
  export let dark=false;
  export let onDrill:(row:Bucket)=>void;
  let el:HTMLDivElement;
  let chart:EChartsType|undefined;
  let ready=false;
  $: plotted=rows.some(row=>typeof row.ms==='number');
  function render(data:Bucket[],g:ResolvedGrain,night:boolean,visible:boolean){
    if(!chart||!visible)return;
    const fg=night?'#aebac6':'#586772',accent=night?'#82dcb7':'#167a61',grid=night?'#35454f':'#dce5e3';
    const hours=data.some(r=>typeof r.ms==='number'&&r.ms>=3600000);
    const type=g==='month'?'月':g==='week'?'週':'日';
    chart.setOption({
      animation:false,aria:{enabled:true,decal:{show:true},description:`${grainLabel(g)}の再生時間。月や週をクリックすると日別に切り替えられます。正確な数値は詳細表にあります。`},
      grid:{top:30,left:12,right:20,bottom:18,containLabel:true},
      tooltip:{trigger:'axis',renderMode:'richText',confine:true,backgroundColor:night?'#1c2b34':'#ffffff',borderColor:grid,textStyle:{color:night?'#e3ecee':'#152c32'},
        formatter:(params:any)=>{const p=Array.isArray(params)?params[0]:params;const row=data[p?.dataIndex];return row?bucketLines(row):'';}},
      xAxis:{type:'category',data:data.map(r=>r.key),triggerEvent:g!=='day',axisTick:{show:false},axisLine:{lineStyle:{color:grid}},axisLabel:{color:fg,hideOverlap:true,formatter:(v:string)=>g==='day'||g==='week'?v.slice(5):v}},
      yAxis:{type:'value',min:0,splitNumber:4,name:hours?'時間':'分',nameTextStyle:{color:fg},axisLabel:{color:fg,formatter:(v:number)=>number(v/(hours?3600000:60000))},splitLine:{lineStyle:{color:grid,type:'dashed'}}},
      series:[{name:`${type}の再生時間`,type:'bar',barMaxWidth:38,cursor:g==='day'?'default':'pointer',data:data.map(r=>({
        value:typeof r.ms==='number'?r.ms:null,itemStyle:{color:accent,opacity:r.status==='partial'?.55:1,borderRadius:[4,4,0,0],borderColor:r.status==='partial'?fg:'transparent',borderWidth:r.status==='partial'?1:0}
      }))}]
    },{notMerge:true,silent:true});
  }
  onMount(()=>{
    chart=init(el,undefined,{renderer:'svg'});
    const observer=new ResizeObserver(()=>chart?.resize());observer.observe(el);
    chart.on('click',(params:any)=>{
      if(grain==='day')return;
      const row=params.componentType==='xAxis'?rows.find(r=>r.key===String(params.value)):rows[params.dataIndex];
      if(row)onDrill(row);
    });
    ready=true;
    return()=>{observer.disconnect();chart?.dispose();chart=undefined;};
  });
  $: render(rows,grain,dark,ready);
</script>
<div class="timeline-plot-wrap">
  <div class="timeline-plot" bind:this={el} role="img" aria-label={grainLabel(grain)+'の再生時間。正確な数値は詳細表で確認できます。'}></div>
  {#if !plotted}<p class="subtle chart-placeholder">再生時間の数値がありません。未計測や観測範囲外は0として描きません。</p>{/if}
</div>

