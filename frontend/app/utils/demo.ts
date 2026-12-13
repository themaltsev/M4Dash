import { defaults, type Snapshot, type Status, type Settings } from "./model";
const GiB = 1073741824;
export const demoStatus: Status = {
  version: "0.2.0-preview",
  platform: "Windows 11",
  hostname: "HOME-PC · DEMO",
  architecture: "x64",
  uptime_s: 86400,
  capabilities: { taskbar: true, autostart: true, updates: false },
  metric_options: [
    { id: "", label: "Не выбрано" },
    { id: "cpu", label: "CPU" },
    { id: "gpu", label: "GPU" },
    { id: "ram", label: "RAM" },
    { id: "llm", label: "LLM" },
    { id: "motherboard", label: "MBR" },
    { id: "network:rx", label: "Сеть ↓" },
    { id: "network:tx", label: "Сеть ↑" },
    { id: "disk:disk:ssd:rw", label: "SSD · Чтение / запись" },
    { id: "fan:cpu", label: "CPU Fan" },
  ],
};
export const demoSettings = (): Settings => ({
  ...defaults(),
  strata_api: "http://127.0.0.1:18080",
  groups: [
    { id: "g1", name: "Группа 1", top: "cpu", bottom: "gpu", width: 160 },
    { id: "g2", name: "Группа 2", top: "ram", bottom: "llm", width: 160 },
    {
      id: "g3",
      name: "Группа 3",
      top: "network:rx",
      bottom: "network:tx",
      width: 150,
    },
  ],
});
export function demoSnapshot(t = 0): Snapshot {
  const wave = (base: number, amp: number, offset = 0) =>
    Math.round(
      base +
        amp * Math.sin(t / 4 + offset) +
        amp * 0.25 * Math.cos(t / 2 + offset),
    );
  return {
    timestamp_ms: Date.now(),
    cpu: {
      id: "cpu",
      name: "AMD Ryzen 5 5600X",
      detail: "6 ядер · 12 потоков",
      usage_pct: wave(28, 12),
      temperature_c: 54,
      frequency_mhz: 3700,
      threads: 12,
    },
    gpu: {
      id: "gpu",
      name: "NVIDIA GeForce RTX 3070",
      detail: "Vulkan · 8 ГиБ VRAM",
      usage_pct: wave(72, 9, 2),
      temperature_c: 58,
      used_bytes: 7.6 * GiB,
      total_bytes: 8 * GiB,
    },
    ram: {
      id: "ram",
      name: "DDR4 · 3600 МГц",
      usage_pct: 79,
      used_bytes: 25.1 * GiB,
      total_bytes: 31.9 * GiB,
    },
    motherboard: {
      name: "Gigabyte B550 GAMING X V2",
      sensors: [
        { id: "m1", name: "Чипсет", value: 42, unit: "°C" },
        { id: "m2", name: "VRM MOS", value: 47, unit: "°C" },
        { id: "m3", name: "PCIe x16", value: 45, unit: "°C" },
        { id: "m4", name: "System 1", value: 32, unit: "°C" },
      ],
    },
    fans: [
      { id: "fan:cpu", name: "CPU Fan", value: 1891, unit: "об/мин" },
      { id: "fan:opt", name: "CPU Optional", value: 1392, unit: "об/мин" },
      { id: "fan:sys1", name: "System Fan 1", value: 0, unit: "об/мин" },
    ],
    disks: [
      {
        id: "disk:hdd",
        name: "DISK300",
        detail: "HDD",
        total_bytes: 298 * GiB,
        used_bytes: 143 * GiB,
        read_bps: 0,
        write_bps: 0,
      },
      {
        id: "disk:ssd",
        name: "SSD250",
        detail: "SSD",
        total_bytes: 223 * GiB,
        used_bytes: 155 * GiB,
        read_bps: 2.1e6,
        write_bps: 0.6e6,
      },
      {
        id: "disk:nvme",
        name: "M2-512",
        detail: "NVMe",
        total_bytes: 476 * GiB,
        used_bytes: 291 * GiB,
        read_bps: 11.05e6,
        write_bps: 2.8e6,
      },
    ],
    networks: [
      {
        id: "net:eth",
        name: "Ethernet 3",
        rx_bps: wave(400000, 130000),
        tx_bps: wave(1000000, 240000),
      },
    ],
    llm: {
      available: true,
      provider: "RustingStrata",
      model: "Qwen3.8-35B-A3B-Q4_K_M",
      phase: "decode",
      speed_tps: wave(49, 3),
      prefill_last_tps: 226.6,
      decode_last_tps: 48.9,
      progress_pct: null,
      context_used: 34693,
      context_total: 160000,
      prompt_tokens: 34693,
      completion_tokens: 395,
      cached_tokens: 34021,
      vram_used_bytes: 7.6 * GiB,
      vram_total_bytes: 8 * GiB,
      device: "RTX 3070",
      backend: "Vulkan",
      requests: [
        {
          id: "demo1",
          timestamp_ms: Date.now() - 60000,
          prompt_tokens: 34693,
          cached_tokens: 34021,
          completion_tokens: 395,
          prefill_tps: 226.6,
          decode_tps: 48.9,
        },
      ],
    },
  };
}
