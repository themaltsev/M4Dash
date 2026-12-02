<script setup lang="ts" generic="T extends string | number">
const props = defineProps<{ modelValue: T; options: readonly { value: T; label: string }[]; label: string; disabled?: boolean; compact?: boolean }>();
const emit = defineEmits<{ "update:modelValue": [value: T] }>();
const id = useId();
const trigger = ref<HTMLButtonElement>();
const menu = ref<HTMLElement>();
const open = ref(false);
const active = ref(-1);
const placement = ref<Record<string,string>>({});
const text = computed(() => props.options.find(o => o.value === props.modelValue)?.label ?? String(props.modelValue));
const sounds = useUiSounds();
let search = "";
let searchTime = 0;
function close() { open.value = false; search = ""; }
function position() {
  if (!trigger.value || !open.value) return;
  const r = trigger.value.getBoundingClientRect();
  const view = window.visualViewport;
  const vw = view?.width ?? innerWidth, vh = view?.height ?? innerHeight;
  const vx = view?.offsetLeft ?? 0, vy = view?.offsetTop ?? 0;
  const width = Math.min(Math.max(r.width, props.compact ? 124 : 192), vw - 16);
  const below = vy + vh - r.bottom - 14, above = r.top - vy - 14;
  const up = below < Math.min(260,props.options.length*38+12) && above > below;
  const height = Math.max(48, Math.min(300, up ? above : below));
  const cs = getComputedStyle(trigger.value);
  const vars: Record<string,string> = {};
  for (const name of ["--text","--secondary","--surface","--control","--border","--accent","--accent-rgb","--accent-soft","--accent-border","--shadow"]) vars[name] = cs.getPropertyValue(name);
  placement.value = {...vars, width:width+"px",left:Math.max(vx+8,Math.min(r.left,vx+vw-width-8))+"px",
    maxHeight:height+"px", ...(up ? {bottom:innerHeight-r.top+6+"px",top:"auto"} : {top:r.bottom+6+"px",bottom:"auto"})};
}
function scrollActive() {
  nextTick(() => {
    const list = menu.value;
    const option = list?.querySelector<HTMLElement>('[data-active="true"]');
    if (!list || !option) return;
    const outer = list.getBoundingClientRect(), inner = option.getBoundingClientRect();
    if (inner.top < outer.top) list.scrollTop += inner.top - outer.top - 4;
    else if (inner.bottom > outer.bottom) list.scrollTop += inner.bottom - outer.bottom + 4;
  });
}
function show() {
  if (props.disabled || trigger.value?.matches(":disabled") || !props.options.length) return;
  active.value = Math.max(0,props.options.findIndex(o=>o.value===props.modelValue));
  open.value = true; position(); scrollActive();
}
function choose(index: number) {
  const o = props.options[index];
  if (!o || props.disabled || trigger.value?.matches(":disabled")) { close(); return; }
  emit("update:modelValue",o.value); close(); sounds.play("toggle"); trigger.value?.focus({preventScroll:true});
}
function key(e: KeyboardEvent) {
  if (props.disabled || trigger.value?.matches(":disabled")) return;
  if (e.key==="Escape" && open.value) { e.preventDefault(); e.stopPropagation(); close(); return; }
  if (e.key==="Tab") { close(); return; }
  if (["ArrowDown","ArrowUp","Home","End","Enter"," "].includes(e.key)) {
    e.preventDefault();
    if (!open.value) { show(); if(e.key==="Home") active.value=0; if(e.key==="End") active.value=props.options.length-1; scrollActive(); return; }
    if(e.key==="Enter"||e.key===" ") { choose(active.value); return; }
    const n=props.options.length;
    active.value=e.key==="Home"?0:e.key==="End"?n-1:Math.max(0,Math.min(n-1,active.value+(e.key==="ArrowDown"?1:-1)));
    scrollActive(); return;
  }
  if(e.key.length===1&&!e.ctrlKey&&!e.altKey&&!e.metaKey) {
    if(!open.value) show();
    if(!open.value) return;
    e.preventDefault();
    const now=Date.now(); search=(now-searchTime>650?"":search)+e.key.toLocaleLowerCase(); searchTime=now;
    const i=props.options.findIndex(o=>o.label.toLocaleLowerCase().startsWith(search));
    if(i>=0){active.value=i;scrollActive();}
  }
}
function outside(e: Event) {
  const node=e.target;
  if(node instanceof Node && !trigger.value?.contains(node) && !menu.value?.contains(node)) close();
}
function scroll(e: Event) { if(e.target instanceof Node && menu.value?.contains(e.target)) return; close(); }
function attachListeners() {
  document.addEventListener("pointerdown",outside,true);
  document.addEventListener("scroll",scroll,true);
  window.addEventListener("resize",close);
  window.visualViewport?.addEventListener("resize",close);
}
function detachListeners() {
  document.removeEventListener("pointerdown",outside,true);
  document.removeEventListener("scroll",scroll,true);
  window.removeEventListener("resize",close);
  window.visualViewport?.removeEventListener("resize",close);
}
watch(open, value => { if(value) attachListeners(); else detachListeners(); }, {flush:"sync"});
onBeforeUnmount(detachListeners);
watch(()=>props.disabled,v=>{if(v)close();});
watch(()=>props.options.length, n=>{if(!n)close();else active.value=Math.min(active.value,n-1);});
</script>
<template>
  <button ref="trigger" type="button" class="m4-select" :class="{ 'm4-select--compact':compact, 'm4-select--open':open }"
    role="combobox" aria-haspopup="listbox" :aria-label="label + ': ' + text" :aria-expanded="open"
    :aria-controls="open?id:undefined" :aria-activedescendant="open&&active>=0?id+'-'+active:undefined"
    :disabled="disabled" @click="open?close():show()" @keydown="key" @blur="close">
    <span>{{ text }}</span><svg width="14" height="14" viewBox="0 0 16 16" fill="none" aria-hidden="true"><path d="m4 6 4 4 4-4" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></svg>
  </button>
  <Teleport to="body">
    <div v-if="open" :id="id" ref="menu" class="m4-select-menu" role="listbox" :aria-label="label" :style="placement">
      <div v-for="(o,i) in options" :id="id+'-'+i" :key="o.value" role="option" :aria-selected="o.value===modelValue"
        :data-active="i===active" class="m4-select-option" @pointermove="active=i" @pointerdown.prevent @click="choose(i)">
        <span>{{ o.label }}</span><svg v-if="o.value===modelValue" width="15" height="15" viewBox="0 0 16 16" fill="none" aria-hidden="true"><path d="m3 8 3 3 7-7" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></svg>
      </div>
    </div>
  </Teleport>
</template>
<style scoped>
.m4-select{display:inline-flex;align-items:center;justify-content:space-between;gap:9px;min-width:0;width:100%;height:39px;padding:0 11px;border:1px solid var(--border);border-radius:10px;background:linear-gradient(145deg,var(--surface),var(--control));color:var(--text);text-align:left;font-size:13px;cursor:pointer;box-shadow:inset 0 1px 0 var(--surface-edge);transition:border-color .16s,box-shadow .16s}
.m4-select>span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.m4-select>svg{color:var(--secondary);transition:transform .18s}
.m4-select--open>svg{transform:rotate(180deg)}
.m4-select:hover,.m4-select--open{border-color:var(--accent-border)}
.m4-select:focus-visible{outline:2px solid var(--accent);outline-offset:3px}
.m4-select--compact{width:auto;min-width:82px;height:30px;padding:0 8px;font-size:12px}
.m4-select-menu{position:fixed;z-index:1100;overflow:auto;overscroll-behavior:contain;padding:5px;border:1px solid var(--border);border-radius:12px;background:var(--surface);color:var(--text);box-shadow:0 16px 40px -12px var(--shadow),0 2px 8px #0002;font-size:13px;animation:m4-menu-in .14s ease-out}
.m4-select-option{display:flex;align-items:center;justify-content:space-between;gap:8px;min-height:36px;padding:8px 10px;border-radius:7px;cursor:pointer;line-height:1.35}
.m4-select-option span{min-width:0;overflow-wrap:anywhere}
.m4-select-option[aria-selected=true]{color:var(--text);font-weight:650}
.m4-select-option svg{color:var(--accent)}
.m4-select-option[data-active=true]{background:var(--accent-soft);box-shadow:inset 0 0 0 1px var(--accent-border)}
@keyframes m4-menu-in{from{opacity:0;transform:translateY(-3px)}to{opacity:1;transform:translateY(0)}}
@media(pointer:coarse){.m4-select,.m4-select--compact{min-height:42px}.m4-select-option{min-height:44px}}
@media(prefers-reduced-motion:reduce){.m4-select,.m4-select>svg,.m4-select-menu{transition:none;animation:none}}
</style>
