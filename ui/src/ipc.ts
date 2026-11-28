export interface CursorState {
  cursor_base_size: number;
  mouse_speed: number;
  enhance_precision: boolean;
  mouse_threshold1: number;
  mouse_threshold2: number;
  hover_width: number;
  hover_height: number;
  hover_time_ms: number;
  double_click_ms: number;
  double_click_width: number;
  double_click_height: number;
  cursor_shadow: boolean;
  mouse_trails: number;
  mouse_sonar: boolean;
  mouse_vanish: boolean;
  snap_to_default: boolean;
  click_lock: boolean;
  click_lock_ms: number;
  xmouse_tracking: boolean;
  xmouse_autoraise: boolean;
  xmouse_delay_ms: number;
  wheel_scroll_lines: number;
  wheel_scroll_chars: number;
  contact_viz: boolean;
  gesture_viz: boolean;
  active_scheme: string;
  curve_preset: 'WindowsDefault' | 'RawLinear1to1' | 'PrecisionLowSens' | 'FastFlick';
}

export interface CursorScheme {
  name: string;
  is_user: boolean;
  paths: string[];
}

export interface RoleDescriptor {
  index: number;
  reg_name: string;
  display_name: string;
  ocr_id: number;
}

export interface CurEntryInfo {
  width: number;
  height: number;
  hot_x: number;
  hot_y: number;
  format_desc: string;
  bytes: number;
}

export interface CursorInspection {
  file_name: string;
  file_size: number;
  is_ani: boolean;
  title: string;
  author: string;
  frame_count: number;
  step_count: number;
  jif_rate: number;
  fps: number;
  cycle_ms: number;
  entries: CurEntryInfo[];
}

export interface ChrdSelfTestReport {
  monitor_hz: number;
  cursor_size: number;
  outline: boolean;
  working_frames: number;
  busy_frames: number;
  link_frames: number;
  help_frames: number;
  verified_handles: number;
  total_handles: number;
  build_ms: number;
}

export interface ChrdSnapshot {
  running: boolean;
  monitor_hz: number;
  effective_hz: number;
  actual_size: number;
  total_handles: number;
  frames_pushed: number;
  outline: boolean;
}

export interface SkinCatalogItem {
  id: string;
  name: string;
  family: string;
  repo: string;
  repo_path: string;
  install_folder: string;
  colorway: string;
  series: string;
  format_tag: string;
  description: string;
  preview_url: string;
}

export interface ZipPackInfo {
  subdir: string;
  display_name: string;
  cursor_count: number;
}

export interface BootstrapPayload {
  version: string;
  codename: string;
  state: CursorState;
  schemes: CursorScheme[];
  slotPaths: string[];
  roles: RoleDescriptor[];
  systemDark: boolean;
  accentHex: string;
  initialTheme: 'system' | 'dark' | 'light';
  initialPage: PageId;
  chrdReport: ChrdSelfTestReport;
  chrdReportText: string;
  chrdSnapshot: ChrdSnapshot;
  labInfo: CursorInspection | null;
  labPath: string | null;
  catalog: SkinCatalogItem[];
}

export type PageId = 'tweaks' | 'effects' | 'schemes' | 'skins' | 'lab' | 'chrd';

declare global {
  interface Window {
    ipc?: { postMessage: (msg: string) => void };
    __wchResolve?: (payload: { id: number; ok: boolean; data?: unknown; error?: string }) => void;
    __wchEvent?: (payload: { name: string; data: unknown }) => void;
  }
}

let nextId = 1;
const pending = new Map<number, { resolve: (v: unknown) => void; reject: (e: Error) => void }>();
const listeners = new Map<string, Set<(data: unknown) => void>>();

window.__wchResolve = ({ id, ok, data, error }) => {
  const entry = pending.get(id);
  if (!entry) return;
  pending.delete(id);
  if (ok) {
    entry.resolve(data);
  } else {
    entry.reject(new Error(error || 'Unknown backend error'));
  }
};

window.__wchEvent = ({ name, data }) => {
  const set = listeners.get(name);
  if (!set) return;
  set.forEach((fn) => fn(data));
};

export function invoke<T = unknown>(cmd: string, args: Record<string, unknown> = {}): Promise<T> {
  return new Promise<T>((resolve, reject) => {
    if (!window.ipc) {
      reject(new Error('WCH native IPC bridge is unavailable'));
      return;
    }
    const id = nextId++;
    pending.set(id, {
      resolve: resolve as (v: unknown) => void,
      reject,
    });
    window.ipc.postMessage(JSON.stringify({ id, cmd, args }));
  });
}

export function onBackendEvent<T = unknown>(name: string, fn: (data: T) => void): () => void {
  let set = listeners.get(name);
  if (!set) {
    set = new Set();
    listeners.set(name, set);
  }
  const wrapped = fn as (data: unknown) => void;
  set.add(wrapped);
  return () => {
    set?.delete(wrapped);
  };
}

export function mouseSpeedMultiplier(speed: number): number {
  const table: Record<number, number> = {
    1: 0.03125, 2: 0.0625, 3: 0.125, 4: 0.25, 5: 0.375,
    6: 0.5, 7: 0.625, 8: 0.75, 9: 0.875, 10: 1.0,
    11: 1.25, 12: 1.5, 13: 1.75, 14: 2.0, 15: 2.25,
    16: 2.5, 17: 2.75, 18: 3.0, 19: 3.25, 20: 3.5,
  };
  return table[Math.min(20, Math.max(1, Math.round(speed)))] ?? 1.0;
}
