import {test} from 'node:test'
import { summarizeDisks, summarizeFans, sumMeasured, diskUsagePct, diskTaskbarText, diskDisplayPct } from '../app/utils/model.ts'
import assert from 'node:assert/strict'
import {boardSensorSelected,boardSensorAvailable,taskbarMetricOptions,smoothChartPath,accentLogoFilter,chartPoints,clamp,defaults,emptySnapshot,finite,fmt,gib,move,onAccent,parseSnapshot,pushHistory,rate,rateValue,validHex,phaseLabel} from '../app/utils/model.ts'
test('Unknown is not zero',()=>{assert.equal(fmt(null),'—');assert.equal(gib(undefined),'—');assert.equal(rate(null),'—');assert.equal(fmt(0),'0')})
test('LLM phase labels cover all supported languages and waiting states',()=>{for(const lang of ['ru','en','pt-BR','fa','es','fr','it','zh-CN'] as const){assert.ok(phaseLabel('idle',lang));assert.ok(phaseLabel('no-model',lang));assert.ok(phaseLabel('preparing',lang));assert.ok(phaseLabel('unloading',lang))}assert.equal(phaseLabel('idle','en'),'Waiting');assert.equal(phaseLabel('no-model','en'),'No model loaded')})
test('Binary and decimal rates',()=>{assert.match(rate(1048576,'MiB/s'),/^1,00 MiB\/s$/);assert.match(rate(1048576),/^1,05 MB\/s$/);assert.match(rate(125000,'Mbit/s'),/^1,00 Mbit\/s$/)})
test('Bounded history and unavailable samples',()=>{let a:number[]=[];for(let i=0;i<1000;i++)a=pushHistory(a,i);assert.equal(a.length,90);assert.equal(a[0],910);assert.equal(pushHistory(a,null),a)})
test('Graph points bounded and no fabricated line',()=>{assert.equal(chartPoints([5]),'');assert.equal(chartPoints([0,100]),'0.00,61.00 320.00,3.00');assert.equal(chartPoints([-5,101]),'0.00,61.00 320.00,3.00')})
test('Accent contrast and hex',()=>{assert.equal(onAccent('#FFFFFF'),'#111014');assert.equal(onAccent('#000000'),'#FFFFFF');assert.equal(validHex('#FF8A00'),true);assert.equal(validHex('red'),false)})
test('Reorder without mutation',()=>{const a=[1,2,3];assert.deepEqual(move(a,0,2),[2,3,1]);assert.deepEqual(a,[1,2,3]);assert.deepEqual(move(a,0,-1),a)})
test('Snapshot and isolated settings defaults',()=>{assert.throws(()=>parseSnapshot({}));assert.deepEqual(parseSnapshot(emptySnapshot()),emptySnapshot());const a=defaults(),b=defaults();a.enabled.foo=true;assert.equal(b.enabled.foo,undefined);assert.equal(clamp(3,0,1),1)})
test('Logo follows accent hue and supports neutral custom colors',()=>{assert.equal(accentLogoFilter('#FF8A00'),'hue-rotate(0deg) saturate(1)');assert.notEqual(accentLogoFilter('#25C98A'),accentLogoFilter('#FF8A00'));assert.equal(accentLogoFilter('#808080'),'grayscale(1)');assert.equal(accentLogoFilter('bad'),accentLogoFilter('#FF8A00'))})

test('Smooth graph passes through samples without extra extrema',()=>{assert.equal(smoothChartPath('0,61 160,3 320,61'),'M0,61 C80,61 80,3 160,3 C240,3 240,61 320,61');assert.equal(smoothChartPath(''),'');assert.equal(smoothChartPath('0,NaN 320,61'),'');assert.equal(smoothChartPath('0,1'),'')})

test('Board sensor selection is independent, opt-in and respects master toggle',()=>{
 const s=defaults(),snapshot=emptySnapshot();
 snapshot.motherboard={name:'board',sensors:[{id:'m1',name:'Chipset',value:42,unit:'°C'},{id:'m2',name:'VRM',value:47,unit:'°C'}]};
 assert.equal(boardSensorSelected(s,'m1'),false);
 assert.equal(taskbarMetricOptions(s,null,snapshot).length,1);
 s.enabled.m1=true;s.aliases.m1='Chip';
 assert.deepEqual(taskbarMetricOptions(s,null,snapshot),[{id:'',label:'Не выбрано'},{id:'m1',label:'Chip'}]);
 s.enabled.motherboard=false;
 assert.equal(boardSensorAvailable(s,'m1'),false);
 assert.equal(boardSensorSelected(s,'m1'),true);
 assert.equal(taskbarMetricOptions(s,null,snapshot).length,1);
 s.enabled.motherboard=true;
 assert.equal(boardSensorAvailable(s,'m1'),true);
 assert.equal(boardSensorAvailable(s,'m2'),false);
})

test('Rate conversion preserves missing values and the existing units',()=>{assert.equal(rateValue(null),null);assert.equal(rateValue(NaN),null);assert.equal(rateValue(0),0);assert.equal(rateValue(1048576,'MiB/s'),1);assert.equal(rateValue(1000000,'MB/s'),1);assert.equal(rateValue(125000,'Mbit/s'),1);assert.equal(rate(125000,'Mbit/s'),'1,00 Mbit/s')});

test('Disk totals preserve missing measurements, zeros and raw byte units',()=>{
  const disks=[{id:'a',name:'A',total_bytes:100,read_bps:10,write_bps:0},{id:'b',name:'B',total_bytes:200,read_bps:20,write_bps:5}];
  assert.deepEqual(summarizeDisks(disks),{capacity:300,read:30,write:5});
  assert.deepEqual(summarizeDisks([{...disks[0]!,read_bps:null},disks[1]!]),{capacity:300,read:null,write:5});
  assert.deepEqual(summarizeDisks([]),{capacity:null,read:null,write:null});
  assert.equal(sumMeasured([0,0]),0);
  assert.equal(sumMeasured([1,NaN]),null);
  assert.equal(sumMeasured([1,-1]),null);
});
test('Fan states distinguish stopped and unavailable telemetry',()=>{
  const fan=(value:number|null)=>({id:'fan',name:'Fan',value,unit:'об/мин'});
  assert.deepEqual(summarizeFans([fan(1800),fan(1200),fan(0),fan(null),fan(-1)]),{running:2,stopped:1,unknown:2});
  assert.deepEqual(summarizeFans([]),{running:0,stopped:0,unknown:0});
});

test('Disk fill and compact taskbar rates use one unit and preserve unknown capacity', () => {
  const disk = { id: 'a', name: 'SSD', total_bytes: 200, used_bytes: 150, read_bps: 0, write_bps: 6670000 };
  assert.equal(diskUsagePct(disk), 75);
  assert.equal(diskTaskbarText(disk, 'M2-512', 'Mbit/s'), 'M2-512 75% R:0.00 / W:53.36 Mbit/s');
  assert.equal(diskTaskbarText(disk, 'SSD', 'MB/s'), 'SSD 75% R:0.00 / W:6.67 MB/s');
  assert.equal(diskUsagePct({...disk, used_bytes: 0}), 0);
  assert.equal(diskUsagePct({...disk, used_bytes: null}), null);
  assert.equal(diskUsagePct({...disk, total_bytes: 0}), null);
  assert.equal(diskUsagePct({...disk, used_bytes: 201}), null);
  assert.equal(diskTaskbarText({...disk, used_bytes: null, read_bps: null}, 'SSD'), 'SSD —% R:— / W:6.67 MB/s');
});

test('Disk taskbar percentage mode supports free space and missing capacity', () => {
  const disk = { id: 'a', name: 'SSD', total_bytes: 200, used_bytes: 132, read_bps: 0, write_bps: 6730000 };
  assert.equal(diskDisplayPct(disk), 66);
  assert.equal(diskDisplayPct(disk, 'free'), 34);
  assert.equal(diskTaskbarText(disk, 'M2-512', 'MB/s', 'free'), 'M2-512 34% R:0.00 / W:6.73 MB/s');
  assert.equal(diskDisplayPct({...disk, used_bytes: 0}, 'free'), 100);
  assert.equal(diskDisplayPct({...disk, used_bytes: 200}, 'free'), 0);
  assert.equal(diskDisplayPct({...disk, used_bytes: null}, 'free'), null);
});


test('LHM CPU temperature, motherboard sensors and fans survive frontend snapshot parsing',()=>{
 const snapshot=parseSnapshot({
  timestamp_ms:10,
  cpu:{id:'cpu',name:'Test CPU',usage_pct:20,temperature_c:52.75},
  gpu:null,ram:null,
  motherboard:{name:'Test board',sensors:[{id:'board-temp',name:'System 1',value:31.5,unit:'°C'}]},
  fans:[{id:'board-fan',name:'CPU Fan',value:875,unit:'RPM'}],
  disks:[],networks:[],llm:null,sensor_provider_error:null,
 });
 assert.equal(snapshot.cpu?.temperature_c,52.75);
 assert.equal(finite(snapshot.cpu?.temperature_c),true);
 assert.equal(snapshot.motherboard?.name,'Test board');
 assert.equal(snapshot.motherboard?.sensors[0]?.value,31.5);
 assert.equal(snapshot.fans[0]?.value,875);
});
