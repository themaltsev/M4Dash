<script setup lang="ts">
import { chartPoints, smoothChartPath, fmt, rate, rateValue, finite } from "~/utils/model";
import { summarizeSamples, formatChartNumber, sampleFraction } from "~/utils/chartStats";
const p=withDefaults(defineProps<{values:number[];secondary?:number[];times?:number[];secondaryTimes?:number[];max?:number;min?:number;label?:string;unit?:string;primaryLabel?:string;secondaryLabel?:string;compact?:boolean;network?:boolean}>(),{max:100,min:0,label:"История показателя",unit:"%",primaryLabel:"",secondaryLabel:""});
const id=useId(), limit=ref(90), cursor=ref<number|null>(null);
const keyboardReading=ref("");
const ranges=computed(()=>[30,60,90].filter(n=>n===90||p.values.length>n));
const values=computed(()=>p.values.filter(finite).slice(-limit.value));
const times=computed(()=>p.times?.length===p.values.length?p.times.slice(-limit.value):[]);
const secondary=computed(()=> (p.secondary??[]).filter(finite).slice(-limit.value));
const primaryStats=computed(()=>summarizeSamples(values.value));
const secondaryStats=computed(()=>summarizeSamples(secondary.value));
const networkSummaries=computed(()=>[{name:p.primaryLabel,stats:primaryStats.value,kind:"rx"},{name:p.secondaryLabel,stats:secondaryStats.value,kind:"tx"}]);
const summaries=computed(()=>[{name:p.primaryLabel,stats:primaryStats.value},{name:p.secondaryLabel,stats:secondaryStats.value}].filter(row=>row.stats!==null));
const points=computed(()=>chartPoints(values.value,p.min,p.max));
const primary=computed(()=>smoothChartPath(points.value));
const second=computed(()=>smoothChartPath(chartPoints(secondary.value,p.min,p.max)));
const area=computed(()=>primary.value?primary.value+" L320,64 L0,64 Z":"");
const idx=computed(()=>cursor.value===null?-1:Math.round(cursor.value*Math.max(0,values.value.length-1)));
const x=computed(()=>values.value.length>1?idx.value*320/(values.value.length-1):0);
const pointY=computed(()=>points.value.split(" ").map(point=>Number(point.split(",")[1]??0)));
const y=computed(()=>pointY.value[idx.value]??0);
const timestamp=computed(()=>times.value[idx.value]);
const secondValue=computed(()=>{
 if(!p.secondary)return undefined;
 if(timestamp.value!==undefined && p.secondaryTimes?.length===p.secondary.length){const i=p.secondaryTimes.indexOf(timestamp.value);return i>=0?p.secondary[i]:undefined;}
 return undefined;
});
function display(v:unknown){return ["MiB/s","MB/s","Mbit/s"].includes(p.unit)?rate(v,p.unit):finite(v)?formatChartNumber(v)+" "+p.unit:"—";}
function statRate(v:unknown){return fmt(rateValue(v,p.unit),2);}
function clearCursor(){cursor.value=null;keyboardReading.value="";}
function move(e:PointerEvent){
  const r=(e.currentTarget as HTMLElement).getBoundingClientRect();
  cursor.value=sampleFraction((e.clientX-r.left)/Math.max(1,r.width),values.value.length);
}
function key(e:KeyboardEvent){
  if(!["ArrowLeft","ArrowRight","Home","End","Escape"].includes(e.key))return;
  e.preventDefault();
  if(e.key==="Escape"){clearCursor();return;}
  const count=values.value.length;
  if(!count){keyboardReading.value="Нет измерений";return;}
  const target=e.key==="Home"?0:e.key==="End"?count-1:idx.value<0?(e.key==="ArrowLeft"?count-1:0):Math.max(0,Math.min(count-1,idx.value+(e.key==="ArrowLeft"?-1:1)));
  cursor.value=sampleFraction(target/Math.max(1,count-1),count);
  keyboardReading.value="Измерение "+(target+1)+" из "+count+": "+p.primaryLabel+" "+display(values.value[target])+(secondary.value.length?" ; "+p.secondaryLabel+" "+display(secondValue.value):"");
}
</script>
<template>
 <div class="signature-chart" :class="{ 'chart-compact':compact, 'chart-network':network }">
  <div class="chart-toolbar"><div class="chart-title"><strong>История</strong><span>{{ values.length }} изм.</span></div><div v-if="!network && summaries.length" class="chart-stats" :class="{ 'chart-stats-dual':summaries.length>1 }" aria-label="Статистика выбранных измерений"><div v-for="(row,i) in summaries" :key="i" class="chart-stats-line"><span v-if="row.name" class="chart-series-label">{{ row.name }}</span><span><small>MIN</small> <b>{{ display(row.stats?.min) }}</b></span><span><small>AVG</small> <b>{{ display(row.stats?.avg) }}</b></span><span><small>MAX</small> <b>{{ display(row.stats?.max) }}</b></span></div></div><div v-if="!compact && ranges.length>1" class="chart-ranges" role="group" aria-label="Диапазон измерений"><button v-for="n in ranges" :key="n" type="button" :aria-pressed="limit===n" :aria-label="n===90?'Все доступные измерения':'Последние '+n+' измерений'" @click="limit=n;clearCursor()">{{ n===90&&p.values.length<90?'Все':n }}</button></div></div>
  <div class="chart-body">
  <div class="sparkline signature-plot" :aria-label="label+'; стрелки для просмотра измерений'" role="group" tabindex="0" @pointermove="move" @pointerleave="clearCursor" @keydown="key" @blur="clearCursor">
   <svg viewBox="0 0 320 64" preserveAspectRatio="none" aria-hidden="true">
    <defs><linearGradient :id="id" x1="0%" y1="0%" x2="0%" y2="100%"><stop offset="0%" stop-color="var(--accent)" stop-opacity=".22"/><stop offset="100%" stop-color="var(--accent)" stop-opacity=".015"/></linearGradient></defs>
    <path v-for="g in [3,32,61]" :key="g" :d="'M0 '+g+'H320'" stroke="var(--border)" stroke-dasharray="2 5" opacity=".8"/>
    <path v-if="area" :d="area" :fill="'url(#'+id+')'"/>
    <path v-if="primary" :d="primary" fill="none" stroke="var(--accent-bright)" stroke-width="1.8" vector-effect="non-scaling-stroke"/>
    <path v-if="second" :d="second" fill="none" stroke="var(--accent-secondary)" stroke-width="1.3" stroke-dasharray="3 4" vector-effect="non-scaling-stroke"/>
    <g v-if="idx>=0 && primary"><path :d="'M'+x+' 0V64'" stroke="var(--secondary)" stroke-dasharray="3 3" vector-effect="non-scaling-stroke"/><path :d="'M'+x+' '+y+'h.01'" stroke="var(--accent-bright)" stroke-width="6" stroke-linecap="round" vector-effect="non-scaling-stroke"/></g>
   </svg>
   <span v-if="!primary && !second" class="chart-empty">Недостаточно данных</span>
  </div>
  <div class="chart-axis" aria-hidden="true"><span>{{ display(max) }}</span><span v-if="!compact">{{ display((max+min)/2) }}</span><span>{{ display(min) }}</span></div>
  </div>
  <div class="chart-caption"><span>Ранее</span><span v-if="idx>=0 && values.length" class="chart-reading" aria-live="off">{{ timestamp!==undefined?new Date(timestamp).toLocaleTimeString("ru-RU"):'№ '+(idx+1) }} · {{ primaryLabel }} {{ display(values[idx]) }}<template v-if="secondary.length"> · {{ secondaryLabel }} {{ display(secondValue) }}</template></span><span>Сейчас</span></div>
  <span class="m4-sr-only" role="status" aria-live="polite">{{ keyboardReading }}</span>
  <table v-if="network" class="network-stat-table" aria-label="Статистика измерений">
    <thead><tr><th scope="col">{{ unit }}</th><th scope="col">MIN</th><th scope="col">AVG</th><th scope="col">MAX</th></tr></thead>
    <tbody><tr v-for="row in networkSummaries" :key="row.kind" :class="'net-stat-'+row.kind"><th scope="row">{{ row.name }}</th><td>{{ statRate(row.stats?.min) }}</td><td>{{ statRate(row.stats?.avg) }}</td><td>{{ statRate(row.stats?.max) }}</td></tr></tbody>
  </table>
 </div>
</template>
