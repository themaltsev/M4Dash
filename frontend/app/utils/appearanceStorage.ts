// Browser appearance only. Never persist API addresses, tokens, metrics or agent settings.
export type BrowserAppearance = { accent: string; theme: "dark" | "light" | "system" };
export const appearanceStoragePrefix = "m4dash:appearance:v1:";
export const appearanceStorageKey = (demo: boolean) => appearanceStoragePrefix + (demo ? "demo" : "live");

export function parseBrowserAppearance(raw: string | null): BrowserAppearance | null {
  try {
    const p = JSON.parse(raw ?? "null");
    if (!p || typeof p.accent !== "string" || !/^#[0-9a-f]{6}$/i.test(p.accent)) return null;
    if (p.theme !== "dark" && p.theme !== "light" && p.theme !== "system") return null;
    return { accent: p.accent.toUpperCase(), theme: p.theme };
  } catch { return null; }
}

export function readBrowserAppearance(demo: boolean): BrowserAppearance | null {
  try { return parseBrowserAppearance(localStorage.getItem(appearanceStorageKey(demo))); }
  catch { return null; }
}

export function writeBrowserAppearance(demo: boolean, value: BrowserAppearance) {
  try {
    const valid = parseBrowserAppearance(JSON.stringify({ accent: value.accent, theme: value.theme }));
    if (valid) localStorage.setItem(appearanceStorageKey(demo), JSON.stringify(valid));
  } catch { /* Private browsing / blocked storage: retain in-memory appearance. */ }
}

// Nuxt injects this into the document head before the SPA loader is painted.
// No imports or bundle execution required in the browser.
export const appearanceHeadScript = `(function(){try{
  var demo=/^\\/m4dash(?:\\/|$)/.test(location.pathname)||new URLSearchParams(location.search).get('demo')==='1';
  var p=JSON.parse(localStorage.getItem('${appearanceStoragePrefix}'+(demo?'demo':'live'))||'null');
  if(!p||typeof p.accent!=='string'||!/^#[0-9a-f]{6}$/i.test(p.accent))return;
  if(p.theme!=='light'&&p.theme!=='dark'&&p.theme!=='system')return;
  var root=document.documentElement;
  root.style.setProperty('--m4-startup-accent',p.accent);
  root.dataset.m4StartupTheme=p.theme==='light'||(p.theme==='system'&&matchMedia('(prefers-color-scheme: light)').matches)?'light':'dark';
}catch(e){}})();`;
