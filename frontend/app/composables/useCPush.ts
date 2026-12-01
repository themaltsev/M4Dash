export type PushTone = "success" | "error" | "none";
export type PushPayload = { title: string; text?: string; tone?: PushTone; timeout?: number };
type PushItem = PushPayload & { id: number };
export function useCPush() {
  const item = useState<PushItem | null>("m4dash-cpush", () => null);
  const seq = useState("m4dash-cpush-seq", () => 0);
  const sounds = useUiSounds();
  function show(options: PushPayload) {
    if (!import.meta.client) return;
    const tone = options.tone ?? "none";
    const duplicate = item.value?.title === options.title && item.value?.text === options.text && item.value?.tone === tone;
    item.value = { ...options, tone, timeout: options.timeout ?? (tone === "error" ? 5500 : 3500), id: ++seq.value };
    if (!duplicate && tone !== "none") sounds.play(tone);
  }
  function close() { item.value = null; }
  return { item, show, close };
}
