import { test } from "node:test";
import assert from "node:assert/strict";
import { summarizeSamples, formatChartNumber, sampleFraction } from "../app/utils/chartStats.ts";

test("statistics use only actual selected finite measurements", () => {
  assert.deepEqual(summarizeSamples([10,20,30,NaN,Infinity]), {min:10,avg:20,max:30});
  assert.deepEqual(summarizeSamples([0]), {min:0,avg:0,max:0});
  assert.equal(summarizeSamples([NaN,Infinity]), null);
  assert.equal(summarizeSamples([]), null);
  const selected=[1,2,3,4,5].slice(-3);
  assert.deepEqual(summarizeSamples(selected), {min:3,avg:4,max:5});
});

test("chart numbers use the same precision for min, average and max", () => {
  const constant = summarizeSamples(Array(90).fill(79))!;
  assert.deepEqual([constant.min, constant.avg, constant.max].map(formatChartNumber), ["79","79","79"]);
  assert.equal(formatChartNumber(79.04), "79");
  assert.equal(formatChartNumber(79.14), "79,1");
  assert.equal(formatChartNumber(0), "0");
  assert.equal(formatChartNumber(null), "—");
  assert.equal(formatChartNumber(Infinity), "—");
});

test("pointer positions snap to real samples and handle empty history",()=>{
  assert.equal(sampleFraction(.49,3),.5);
  assert.equal(sampleFraction(.51,3),.5);
  assert.equal(sampleFraction(-1,3),0);
  assert.equal(sampleFraction(2,3),1);
  assert.equal(sampleFraction(.7,1),0);
  assert.equal(sampleFraction(.7,0),null);
  assert.equal(sampleFraction(NaN,3),null);
});
