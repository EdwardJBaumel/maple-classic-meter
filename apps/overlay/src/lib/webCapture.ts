import type { AmmoConfigInput, CompletedRun, SessionSnapshot } from "../types";

export interface ReplaySelfTestReport {
  total_cases: number;
  passed_cases: number;
  accuracy_pct: number;
  end_to_end_exp_gained: number;
  end_to_end_potion_cost: number;
  end_to_end_ammo_cost: number;
  end_to_end_skill_heals: number;
  elapsed_ms: number;
  failures: string[];
}

export interface PngInspectResult {
  reading: {
    level: number | null;
    hp: number | null;
    hp_max: number | null;
    mp: number | null;
    mp_max: number | null;
    exp: number | null;
    exp_pct: number | null;
    quality: string;
    confidence: number;
    parse_us: number;
    raw_text: string;
    calibration: {
      scale_factor: number;
      filter_mode: string;
    };
  };
  used_full_frame_calibrator: boolean;
}

interface WasmModule {
  default: () => Promise<unknown>;
  run_replay_suite_json: () => string;
  WasmMeterEngine: new () => WasmEngineInstance;
}

interface WasmEngineInstance {
  ingest_rgba_frame(
    rgba: Uint8Array,
    width: number,
    height: number,
    timestampMs: number,
    fallbackLevel: number | undefined,
    parseUsHint: number
  ): string;
  inspect_rgba_frame(
    rgba: Uint8Array,
    width: number,
    height: number,
    fallbackLevel: number | undefined,
    parseUsHint: number
  ): string;
  get_snapshot(): string;
  toggle_pause(): string;
  reset_session(): string;
  set_map_name(mapName: string): string;
  update_ammo_profile(
    enabled: boolean,
    skillName: string,
    mpPerCast: number,
    mesosPerCast: number,
    refundRate: number
  ): string;
}

const HISTORY_STORAGE_KEY = "mcm_session_history_v1";

let wasmModPromise: Promise<WasmModule | null> | null = null;
let sharedEngine: WasmEngineInstance | null = null;

/** Lazily loads the compiled Rust WebAssembly module (`mcm-wasm`) when available. */
export async function loadWasmModule(): Promise<WasmModule | null> {
  if (!wasmModPromise) {
    wasmModPromise = (async () => {
      try {
        if (typeof window === "undefined" || !window.location.href.startsWith("http")) {
          return null;
        }
        const modUrl = new URL("./wasm/mcm_wasm.js", window.location.href).href;
        const mod = (await import(/* @vite-ignore */ modUrl)) as unknown as WasmModule;
        await mod.default();
        return mod;
      } catch {
        return null;
      }
    })();
  }
  return wasmModPromise;
}

export async function getWasmEngine(): Promise<WasmEngineInstance | null> {
  if (sharedEngine) return sharedEngine;
  const mod = await loadWasmModule();
  if (!mod) return null;
  sharedEngine = new mod.WasmMeterEngine();
  return sharedEngine;
}

export async function runWasmReplaySelfTest(): Promise<ReplaySelfTestReport | null> {
  const mod = await loadWasmModule();
  if (!mod) return null;
  const t0 = performance.now();
  const raw = mod.run_replay_suite_json();
  const elapsed_ms = performance.now() - t0;
  const parsed = JSON.parse(raw) as Omit<ReplaySelfTestReport, "elapsed_ms">;
  return { ...parsed, elapsed_ms };
}

export async function inspectPngFileWithWasm(
  file: File,
  fallbackLevel?: number
): Promise<PngInspectResult | null> {
  const engine = await getWasmEngine();
  if (!engine) return null;

  const bmp = await createImageBitmap(file);
  const width = bmp.width;
  const height = bmp.height;
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext("2d", { willReadFrequently: true });
  if (!ctx) {
    bmp.close();
    return null;
  }
  ctx.drawImage(bmp, 0, 0);
  const imgData = ctx.getImageData(0, 0, width, height);
  bmp.close();

  const t0 = performance.now();
  const raw = engine.inspect_rgba_frame(
    new Uint8Array(imgData.data.buffer, imgData.data.byteOffset, imgData.data.byteLength),
    width,
    height,
    fallbackLevel,
    0
  );
  const elapsedUs = Math.round((performance.now() - t0) * 1000);
  const parsed = JSON.parse(raw) as PngInspectResult;
  if (parsed.reading.parse_us === 0) {
    parsed.reading.parse_us = elapsedUs;
  }
  return parsed;
}

export interface ScreenCaptureController {
  stop: () => void;
  togglePause: () => Promise<SessionSnapshot | null>;
  reset: () => Promise<{ snapshot: SessionSnapshot; completed_run: CompletedRun | null } | null>;
  updateAmmo: (cfg: AmmoConfigInput) => Promise<SessionSnapshot | null>;
}

/**
 * Starts browser-native screen capture (`getDisplayMedia`) and streams frames into
 * our local Rust WebAssembly engine (`mcm-wasm`). Zero pixels ever leave the browser.
 */
export async function startBrowserScreenCapture(
  onSnapshot: (snap: SessionSnapshot) => void,
  onStopped: () => void
): Promise<ScreenCaptureController> {
  if (!navigator.mediaDevices || !navigator.mediaDevices.getDisplayMedia) {
    throw new Error("Screen Capture API is not supported in this browser.");
  }
  const engine = await getWasmEngine();
  if (!engine) {
    throw new Error("Rust WebAssembly CV module is not loaded.");
  }

  const stream = await navigator.mediaDevices.getDisplayMedia({
    video: { frameRate: { ideal: 2, max: 5 } },
    audio: false,
  });

  const video = document.createElement("video");
  video.srcObject = stream;
  video.muted = true;
  await video.play();

  const canvas = document.createElement("canvas");
  const ctx = canvas.getContext("2d", { willReadFrequently: true });
  const startMs = performance.now();
  let stopped = false;

  const stop = () => {
    if (stopped) return;
    stopped = true;
    window.clearInterval(timerId);
    stream.getTracks().forEach((t) => t.stop());
    video.srcObject = null;
    onStopped();
  };

  stream.getVideoTracks()[0]?.addEventListener("ended", stop);

  const tick = () => {
    if (stopped || !ctx || video.videoWidth < 64 || video.videoHeight < 64) return;
    if (canvas.width !== video.videoWidth || canvas.height !== video.videoHeight) {
      canvas.width = video.videoWidth;
      canvas.height = video.videoHeight;
    }
    ctx.drawImage(video, 0, 0);
    const imgData = ctx.getImageData(0, 0, canvas.width, canvas.height);
    const t0 = performance.now();
    try {
      const json = engine.ingest_rgba_frame(
        new Uint8Array(imgData.data.buffer),
        canvas.width,
        canvas.height,
        t0 - startMs,
        undefined,
        0
      );
      const parseUs = Math.round((performance.now() - t0) * 1000);
      const snap = JSON.parse(json) as SessionSnapshot;
      if (snap.inspector.parse_us === 0) {
        snap.inspector.parse_us = parseUs;
      }
      onSnapshot(snap);
    } catch {
      // Ignore transient frame decode glitches while window is resizing
    }
  };

  const timerId = window.setInterval(tick, 1000);
  tick();

  return {
    stop,
    async togglePause() {
      const snap = JSON.parse(engine.toggle_pause()) as SessionSnapshot;
      onSnapshot(snap);
      return snap;
    },
    async reset() {
      const res = JSON.parse(engine.reset_session()) as {
        snapshot: SessionSnapshot;
        completed_run: CompletedRun | null;
      };
      if (res.completed_run) {
        saveBrowserRun(res.completed_run);
      }
      onSnapshot(res.snapshot);
      return res;
    },
    async updateAmmo(cfg: AmmoConfigInput) {
      const snap = JSON.parse(
        engine.update_ammo_profile(
          cfg.enabled,
          cfg.skill_name,
          cfg.mp_per_cast,
          cfg.mesos_per_cast,
          cfg.refund_rate
        )
      ) as SessionSnapshot;
      onSnapshot(snap);
      return snap;
    },
  };
}

export function loadBrowserHistory(fallback: CompletedRun[]): CompletedRun[] {
  try {
    const raw = window.localStorage.getItem(HISTORY_STORAGE_KEY);
    if (!raw) return fallback;
    const parsed = JSON.parse(raw) as CompletedRun[];
    return Array.isArray(parsed) && parsed.length > 0 ? parsed : fallback;
  } catch {
    return fallback;
  }
}

export function saveBrowserRun(run: CompletedRun): CompletedRun[] {
  const existing = loadBrowserHistory([]);
  const next = [{ ...run, id: existing.length + 1 }, ...existing].slice(0, 100);
  try {
    window.localStorage.setItem(HISTORY_STORAGE_KEY, JSON.stringify(next));
  } catch {
    // Ignore private-browsing storage quota errors
  }
  return next;
}
