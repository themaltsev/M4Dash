import {test} from 'node:test'
import assert from 'node:assert/strict'
import {chartPoints,clamp,defaults,emptySnapshot,fmt,gib,move,onAccent,parseSnapshot,pushHistory,rate,validHex} from '../app/utils/model.ts'
test('Unknown is not zero',()=>{assert.equal(fmt(null),'—');assert.equal(gib(undefined),'—');assert.equal(rate(null),'—');assert.equal(fmt(0),'0')})
test('Binary and decimal rates',()=>{assert.match(rate(1048576),/^1,00 MiB\/s$/);assert.match(rate(125000,'Mbit/s'),/^1,00 Mbit\/s$/)})
test('Bounded history and unavailable samples',()=>{let a:number[]=[];for(let i=0;i<1000;i++)a=pushHistory(a,i);assert.equal(a.length,90);assert.equal(a[0],910);assert.equal(pushHistory(a,null),a)})
test('Graph points bounded and no fabricated line',()=>{assert.equal(chartPoints([5]),'');assert.equal(chartPoints([0,100]),'0.00,61.00 320.00,3.00');assert.equal(chartPoints([-5,101]),'0.00,61.00 320.00,3.00')})
test('Accent contrast and hex',()=>{assert.equal(onAccent('#FFFFFF'),'#111014');assert.equal(onAccent('#000000'),'#FFFFFF');assert.equal(validHex('#FF8A00'),true);assert.equal(validHex('red'),false)})
test('Reorder without mutation',()=>{const a=[1,2,3];assert.deepEqual(move(a,0,2),[2,3,1]);assert.deepEqual(a,[1,2,3]);assert.deepEqual(move(a,0,-1),a)})
test('Snapshot and isolated settings defaults',()=>{assert.throws(()=>parseSnapshot({}));assert.deepEqual(parseSnapshot(emptySnapshot()),emptySnapshot());const a=defaults(),b=defaults();a.enabled.foo=true;assert.equal(b.enabled.foo,undefined);assert.equal(clamp(3,0,1),1)})
