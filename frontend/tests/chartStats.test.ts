import { test } from "node:test";
import assert from "node:assert/strict";
import { summarizeSamples } from "../app/utils/chartStats.ts";

test("statistics use only actual selected finite measurements", () => {
  assert.deepEqual(summarizeSamples([10,20,30,NaN,Infinity]), {min:10,avg:20,max:30});
  assert.deepEqual(summarizeSamples([0]), {min:0,avg:0,max:0});
  assert.equal(summarizeSamples([NaN,Infinity]), null);
  assert.equal(summarizeSamples([]), null);
  const selected=[1,2,3,4,5].slice(-3);
  assert.deepEqual(summarizeSamples(selected), {min:3,avg:4,max:5});
});
