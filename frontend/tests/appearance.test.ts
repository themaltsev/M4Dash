import { test } from "node:test";
import assert from "node:assert/strict";
import { appearanceHeadScript, appearanceStorageKey, parseBrowserAppearance } from "../app/utils/appearanceStorage.ts";

test("Appearance validates custom accents, themes, and malformed storage", () => {
  assert.deepEqual(parseBrowserAppearance('{"accent":"#25c98a","theme":"light","token":"never retain"}'), { accent: "#25C98A", theme: "light" });
  for (const raw of [null, "bad json", "{}", '{"accent":"red","theme":"dark"}', '{"accent":"#FF8A00","theme":"other"}']) assert.equal(parseBrowserAppearance(raw), null);
  assert.notEqual(appearanceStorageKey(true), appearanceStorageKey(false));
});
test("Early head script restores accent and system theme before Vue", async () => {
  const { runInNewContext } = await import("node:vm");
  const attrs: Record<string,string> = {};
  const dataset: Record<string,string> = {};
  runInNewContext(appearanceHeadScript, {
    location: { pathname: "/m4dash/", search: "" }, URLSearchParams,
    localStorage: { getItem: (key: string) => key === appearanceStorageKey(true) ? '{"accent":"#956BFF","theme":"system"}' : null },
    document: { documentElement: { dataset, style: { setProperty: (k:string,v:string) => { attrs[k]=v; } } } },
    matchMedia: () => ({ matches: true }),
  });
  assert.equal(attrs["--m4-startup-accent"], "#956BFF");
  assert.equal(dataset.m4StartupTheme, "light");
});
