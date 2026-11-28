import React, { useCallback, useEffect, useId, useMemo, useState } from 'react';
import {
  Badge,
  Button,
  Card,
  Checkbox,
  Dialog,
  DialogActions,
  DialogBody,
  DialogContent,
  DialogSurface,
  DialogTitle,
  Divider,
  Dropdown,
  FluentProvider,
  Input,
  Label,
  Option,
  ProgressBar,
  Slider,
  Spinner,
  Switch,
  Tab,
  TabList,
  Text,
  Title2,
  Title3,
  Toast,
  ToastBody,
  Toaster,
  ToastTitle,
  Tooltip,
  makeStyles,
  mergeClasses,
  tokens,
  useToastController,
  webDarkTheme,
  webLightTheme,
} from '@fluentui/react-components';
import type { Theme } from '@fluentui/react-components';
import {
  ArrowClockwise20Regular,
  ArrowDownload20Regular,
  ArrowReset20Regular,
  CloudArrowDown20Regular,
  Code20Regular,
  Cursor20Regular,
  CursorClick20Regular,
  Desktop20Regular,
  Dismiss16Regular,
  Flash20Regular,
  Archive20Regular,
  FolderOpen20Regular,
  Layer20Regular,
  Maximize16Regular,
  Open16Regular,
  Pause16Regular,
  Play16Regular,
  Search20Regular,
  Settings20Regular,
  Sparkle20Regular,
  Subtract16Regular,
  WeatherMoon20Regular,
  WeatherSunny20Regular,
} from '@fluentui/react-icons';
import { CurveCanvas } from './CurveCanvas';
import {
  invoke,
  mouseSpeedMultiplier,
  onBackendEvent,
  type BootstrapPayload,
  type ChrdSelfTestReport,
  type ChrdSnapshot,
  type CursorInspection,
  type CursorScheme,
  type CursorState,
  type PageId,
  type RoleDescriptor,
  type SkinCatalogItem,
  type ZipPackInfo,
} from './ipc';

type ThemeMode = 'system' | 'dark' | 'light';
type BackdropMode = 'mica' | 'mica_alt' | 'acrylic';

const CURVE_OPTIONS = [
  'Windows Default (Ballistic Accel)',
  'MarkC-Style Linear 1:1 (Zero Accel Curve)',
  'Precision Low-Sens (Micro-Aim)',
  'Fast Flick (High Velocity Boost)',
];

const CURVE_INDEX_MAP: Record<CursorState['curve_preset'], number> = {
  WindowsDefault: 0,
  RawLinear1to1: 1,
  PrecisionLowSens: 2,
  FastFlick: 3,
};

const CHRD_MODES = [
  'Smart Daemon (Working / Busy / Link / Help on Demand)',
  'Live Preview: Working (Orbital Arc on Main Cursor)',
  'Live Preview: Busy (Rotating + ↔ × on Main Cursor)',
  'Live Preview: Link (Breathing Brackets on Main Cursor)',
  'Live Preview: Help (Floating ? on Main Cursor)',
];

const CHRD_SPEEDS = [
  'Native DWM VSync (Monitor Max Hz — 144/240/360+ FPS)',
  '60 FPS (Compare Native .ani Ceiling)',
  '20 FPS (Compare Stock Windows Aero)',
];

const CHRD_SIZES: Array<{ label: string; px: number }> = [
  { label: 'Auto (Match Windows DPI & CursorBaseSize)', px: 0 },
  { label: '32 × 32 px', px: 32 },
  { label: '48 × 48 px', px: 48 },
  { label: '64 × 64 px', px: 64 },
  { label: '96 × 96 px', px: 96 },
  { label: '128 × 128 px', px: 128 },
];

const SERIES_FILTERS = ['All', 'Standard', 'NoShadows', 'NoBorders', 'NoShadows+Borders'] as const;

const useStyles = makeStyles({
  shell: {
    display: 'grid',
    gridTemplateRows: '46px 1fr',
    width: '100vw',
    height: '100vh',
    overflow: 'hidden',
    backgroundColor: 'transparent',
  },
  titlebar: {
    display: 'grid',
    gridTemplateColumns: '1fr auto auto',
    alignItems: 'center',
    paddingLeft: '14px',
    gap: '8px',
    height: '46px',
    borderBottom: `1px solid ${tokens.colorNeutralStroke3}`,
  },
  dragRegion: {
    display: 'flex',
    alignItems: 'center',
    gap: '10px',
    height: '100%',
    minWidth: 0,
    cursor: 'default',
  },
  titleLogo: {
    width: '22px',
    height: '22px',
    borderRadius: '5px',
    flexShrink: 0,
  },
  titleControls: {
    display: 'flex',
    alignItems: 'center',
    gap: '6px',
    paddingRight: '6px',
  },
  captionGroup: {
    display: 'flex',
    alignItems: 'stretch',
    height: '100%',
  },
  captionBtn: {
    width: '44px',
    height: '46px',
    border: 'none',
    backgroundColor: 'transparent',
    color: tokens.colorNeutralForeground1,
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    cursor: 'pointer',
    transition: 'background-color 120ms ease',
    ':hover': {
      backgroundColor: tokens.colorSubtleBackgroundHover,
    },
    ':focus-visible': {
      outline: `2px solid ${tokens.colorStrokeFocus2}`,
      outlineOffset: '-2px',
    },
  },
  captionClose: {
    ':hover': {
      backgroundColor: '#c42b1c',
      color: '#ffffff',
    },
  },
  body: {
    display: 'grid',
    gridTemplateColumns: '248px 1fr',
    minHeight: 0,
    overflow: 'hidden',
  },
  sidebar: {
    display: 'flex',
    flexDirection: 'column',
    justifyContent: 'space-between',
    padding: '12px 10px 14px 12px',
    gap: '12px',
    minHeight: 0,
    overflow: 'hidden',
  },
  navList: {
    display: 'flex',
    flexDirection: 'column',
    gap: '4px',
  },
  navBtn: {
    justifyContent: 'flex-start',
    height: '40px',
    borderRadius: '8px',
    fontWeight: tokens.fontWeightRegular,
    position: 'relative',
    paddingLeft: '14px',
  },
  navBtnActive: {
    backgroundColor: tokens.colorSubtleBackgroundSelected,
    fontWeight: tokens.fontWeightSemibold,
    '::before': {
      content: '""',
      position: 'absolute',
      left: '3px',
      top: '9px',
      bottom: '9px',
      width: '3px',
      borderRadius: '999px',
      backgroundColor: tokens.colorBrandForeground1,
    },
  },
  liveCard: {
    padding: '12px',
    borderRadius: '12px',
    display: 'flex',
    flexDirection: 'column',
    gap: '8px',
  },
  liveHeader: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
  },
  liveStage: {
    display: 'grid',
    gridTemplateColumns: '1fr 1fr',
    gap: '6px',
    padding: '6px',
    borderRadius: '8px',
    border: `1px solid ${tokens.colorNeutralStroke2}`,
    backgroundColor: tokens.colorNeutralBackground3,
    justifyItems: 'center',
  },
  liveImg: {
    width: '76px',
    height: '76px',
    borderRadius: '6px',
    display: 'block',
  },
  stageOuter: {
    padding: '6px 14px 14px 4px',
    minHeight: 0,
    display: 'flex',
    flexDirection: 'column',
  },
  stageSurface: {
    flex: 1,
    minHeight: 0,
    borderRadius: '12px',
    border: `1px solid ${tokens.colorNeutralStroke2}`,
    padding: '22px 24px 26px',
  },
  pageStack: {
    display: 'flex',
    flexDirection: 'column',
    gap: '14px',
    maxWidth: '1040px',
  },
  pageHeader: {
    display: 'flex',
    flexDirection: 'column',
    gap: '4px',
    marginBottom: '2px',
  },
  card: {
    padding: '16px 18px',
    borderRadius: '10px',
    display: 'flex',
    flexDirection: 'column',
    gap: '12px',
  },
  cardHeaderRow: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: '12px',
    flexWrap: 'wrap',
  },
  twoCol: {
    display: 'grid',
    gridTemplateColumns: 'repeat(2, minmax(0, 1fr))',
    gap: '14px',
  },
  curveGrid: {
    display: 'grid',
    gridTemplateColumns: '1fr 272px',
    gap: '18px',
    alignItems: 'center',
  },
  previewBox: {
    padding: '10px',
    borderRadius: '10px',
    border: `1px solid ${tokens.colorNeutralStroke2}`,
    backgroundColor: tokens.colorNeutralBackground3,
    display: 'flex',
    flexDirection: 'column',
    alignItems: 'center',
    gap: '6px',
  },
  presetRow: {
    display: 'flex',
    flexWrap: 'wrap',
    gap: '8px',
  },
  sliderRow: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
  },
  switchGrid: {
    display: 'grid',
    gridTemplateColumns: 'repeat(2, minmax(0, 1fr))',
    gap: '8px 16px',
  },
  monoBox: {
    padding: '10px 12px',
    borderRadius: '8px',
    backgroundColor: tokens.colorNeutralBackground3,
    border: `1px solid ${tokens.colorNeutralStroke2}`,
    fontSize: '12px',
    lineHeight: '1.55',
    whiteSpace: 'pre-wrap',
    wordBreak: 'break-word',
  },
  catalogGrid: {
    display: 'grid',
    gridTemplateColumns: 'repeat(auto-fill, minmax(256px, 1fr))',
    gap: '12px',
  },
  skinCard: {
    padding: '12px 14px',
    borderRadius: '10px',
    display: 'flex',
    flexDirection: 'column',
    gap: '8px',
    justifyContent: 'space-between',
  },
  skinBadges: {
    display: 'flex',
    flexWrap: 'wrap',
    gap: '5px',
  },
  filterBar: {
    display: 'flex',
    flexWrap: 'wrap',
    gap: '8px',
    alignItems: 'center',
  },
  formRow: {
    display: 'grid',
    gridTemplateColumns: '110px 1fr',
    alignItems: 'center',
    gap: '10px',
  },
  loadingCenter: {
    display: 'flex',
    flexDirection: 'column',
    alignItems: 'center',
    justifyContent: 'center',
    gap: '12px',
    width: '100vw',
    height: '100vh',
  },
});

function buildFluentTheme(isDark: boolean): Theme {
  const base = isDark ? webDarkTheme : webLightTheme;
  return {
    ...base,
    colorNeutralBackground1: isDark ? '#242731' : '#ffffff',
    colorNeutralBackground2: isDark ? '#1c1e26' : '#f4f6fa',
    colorNeutralBackground3: isDark ? '#14161d' : '#eaedf4',
    colorNeutralStroke2: isDark ? 'rgba(255, 255, 255, 0.09)' : 'rgba(15, 23, 42, 0.09)',
    colorNeutralStroke3: isDark ? 'rgba(255, 255, 255, 0.06)' : 'rgba(15, 23, 42, 0.06)',
  };
}

export const App: React.FC = () => {
  const styles = useStyles();
  const toasterId = useId();
  const { dispatchToast } = useToastController(toasterId);

  const [boot, setBoot] = useState<BootstrapPayload | null>(null);
  const [state, setState] = useState<CursorState | null>(null);
  const [schemes, setSchemes] = useState<CursorScheme[]>([]);
  const [slotPaths, setSlotPaths] = useState<string[]>([]);
  const [roles, setRoles] = useState<RoleDescriptor[]>([]);
  const [catalog, setCatalog] = useState<SkinCatalogItem[]>([]);

  const [page, setPage] = useState<PageId>('tweaks');
  const [themeMode, setThemeMode] = useState<ThemeMode>('system');
  const [backdrop, setBackdrop] = useState<BackdropMode>('mica');
  const [systemDark, setSystemDark] = useState(true);

  const [animPaused, setAnimPaused] = useState(false);
  const [animTick, setAnimTick] = useState(0);
  const [previewRev, setPreviewRev] = useState(0);

  // Page 2 (Schemes & Slots)
  const [selectedScheme, setSelectedScheme] = useState('');
  const [selectedSlot, setSelectedSlot] = useState(0);

  // Page 3 (Skins & Cross Series)
  const [skinSearch, setSkinSearch] = useState('');
  const [seriesFilter, setSeriesFilter] = useState<string>('All');
  const [familyFilter, setFamilyFilter] = useState<string>('All');
  const [remoteZipUrl, setRemoteZipUrl] = useState('');
  const [busyPackId, setBusyPackId] = useState<string | null>(null);
  const [dlProgress, setDlProgress] = useState<{ packId: string; done: number; total: number; file: string } | null>(null);
  const [zipDialog, setZipDialog] = useState<{ zipPath: string; packs: ZipPackInfo[] } | null>(null);

  // Page 4 (Lab)
  const [labInfo, setLabInfo] = useState<CursorInspection | null>(null);
  const [labPath, setLabPath] = useState<string | null>(null);
  const [patchJif, setPatchJif] = useState(1);

  // Page 5 (CHRD)
  const [chrdSnap, setChrdSnap] = useState<ChrdSnapshot | null>(null);
  const [chrdReportText, setChrdReportText] = useState('');
  const [chrdReport, setChrdReport] = useState<ChrdSelfTestReport | null>(null);
  const [chrdModeIdx, setChrdModeIdx] = useState(0);
  const [chrdSpeedIdx, setChrdSpeedIdx] = useState(0);
  const [chrdSizeIdx, setChrdSizeIdx] = useState(0);
  const [chrdOutline, setChrdOutline] = useState(false);

  const notify = useCallback(
    (message: string, intent: 'success' | 'info' | 'warning' | 'error' = 'success') => {
      dispatchToast(
        <Toast>
          <ToastTitle>{intent === 'error' ? 'Action failed' : 'WCH v2.0 Logarithm'}</ToastTitle>
          <ToastBody>{message}</ToastBody>
        </Toast>,
        { intent, timeout: 2800 },
      );
    },
    [dispatchToast],
  );

  // Sync <meta name="color-scheme"> + localStorage per modern-web-guidance `dark-mode-toggle`
  const applyColorSchemeMeta = useCallback((mode: ThemeMode, persist: boolean) => {
    const meta = document.querySelector<HTMLMetaElement>('meta[name="color-scheme"]');
    if (meta) {
      meta.content = mode === 'system' ? 'light dark' : mode;
    }
    if (persist) {
      try {
        if (mode === 'system') localStorage.removeItem('color-scheme');
        else localStorage.setItem('color-scheme', mode);
      } catch {
        // Ignore blocked storage
      }
    }
  }, []);

  // Track OS prefers-color-scheme reactively without ever mutating stored user overrides
  useEffect(() => {
    const mq = window.matchMedia('(prefers-color-scheme: dark)');
    const onChange = (e: MediaQueryListEvent) => setSystemDark(e.matches);
    mq.addEventListener('change', onChange);
    return () => mq.removeEventListener('change', onChange);
  }, []);

  // Bootstrap from Rust native backend
  useEffect(() => {
    let active = true;
    invoke<BootstrapPayload>('get_bootstrap')
      .then((data) => {
        if (!active) return;
        setBoot(data);
        setState(data.state);
        setSchemes(data.schemes);
        setSlotPaths(data.slotPaths);
        setRoles(data.roles);
        setCatalog(data.catalog);
        setSystemDark(data.systemDark);
        setSelectedScheme(data.state.active_scheme);
        setLabInfo(data.labInfo);
        setLabPath(data.labPath);
        if (data.labInfo?.is_ani) setPatchJif(Math.min(10, Math.max(1, data.labInfo.jif_rate)));
        setChrdReport(data.chrdReport);
        setChrdReportText(data.chrdReportText);
        setChrdSnap(data.chrdSnapshot);
        setPage(data.initialPage);

        let resolvedMode: ThemeMode = data.initialTheme;
        if (resolvedMode === 'system') {
          try {
            const saved = localStorage.getItem('color-scheme');
            if (saved === 'dark' || saved === 'light') resolvedMode = saved;
          } catch {
            // ignore
          }
        }
        setThemeMode(resolvedMode);
        applyColorSchemeMeta(resolvedMode, false);
        invoke('set_window_appearance', { theme: resolvedMode, backdrop: 'mica' }).catch(() => {});
      })
      .catch((err) => {
        notify(`Bootstrap failed: ${err.message}`, 'error');
      });

    const offDl = onBackendEvent<{ packId: string; done: number; total: number; file: string }>(
      'download_progress',
      (ev) => setDlProgress(ev),
    );
    return () => {
      active = false;
      offDl();
    };
  }, [applyColorSchemeMeta, notify]);

  // Update document <title> dynamically on SPA page transitions (WCAG 2.4.2)
  useEffect(() => {
    const names: Record<PageId, string> = {
      tweaks: 'Pointer & Precision',
      effects: 'Effects & X-Mouse',
      schemes: 'Schemes & 17 Slots',
      skins: 'Cursor Skins & Cross Series',
      lab: '.cur / .ani FPS Lab',
      chrd: 'CHRD 144Hz+ VSync',
    };
    document.title = `${names[page]} | WCH v2.0 "Logarithm"`;
  }, [page]);

  // Controlled animation ticker for live cursor/CHRD previews (pauses on user button or reduced motion)
  useEffect(() => {
    if (animPaused) return;
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (reduced) return;
    const id = window.setInterval(() => {
      setAnimTick((t) => (t + 1) % 240);
    }, 85);
    return () => window.clearInterval(id);
  }, [animPaused]);

  // Poll CHRD telemetry while running on the CHRD page
  useEffect(() => {
    if (page !== 'chrd' || !chrdSnap?.running) return;
    const id = window.setInterval(() => {
      invoke<{ snapshot: ChrdSnapshot }>('chrd_snapshot')
        .then((r) => setChrdSnap(r.snapshot))
        .catch(() => {});
    }, 500);
    return () => window.clearInterval(id);
  }, [page, chrdSnap?.running]);

  const isDark = themeMode === 'dark' || (themeMode === 'system' && systemDark);
  const fluentTheme = useMemo(() => buildFluentTheme(isDark), [isDark]);

  const cycleTheme = () => {
    const next: ThemeMode = themeMode === 'system' ? 'dark' : themeMode === 'dark' ? 'light' : 'system';
    setThemeMode(next);
    applyColorSchemeMeta(next, true);
    invoke('set_window_appearance', { theme: next, backdrop }).catch(() => {});
    notify(`Theme switched to ${next === 'system' ? 'System' : next === 'dark' ? 'Dark' : 'Light'} mode`, 'info');
  };

  const cycleBackdrop = () => {
    const next: BackdropMode = backdrop === 'mica' ? 'mica_alt' : backdrop === 'mica_alt' ? 'acrylic' : 'mica';
    setBackdrop(next);
    invoke('set_window_appearance', { theme: themeMode, backdrop: next }).catch(() => {});
    const lbl = next === 'mica' ? 'Mica Base' : next === 'mica_alt' ? 'Mica Alt' : 'Desktop Acrylic';
    notify(`Backdrop → ${lbl}`, 'info');
  };

  const openWinSettings = async (target: string, label: string) => {
    try {
      await invoke('open_windows_settings', { target });
      notify(`Opened ${label}`, 'info');
    } catch (e) {
      notify((e as Error).message, 'error');
    }
  };

  const handleRefreshAll = async () => {
    try {
      const res = await invoke<{ state: CursorState; schemes: CursorScheme[]; slotPaths: string[] }>('refresh_all');
      setState(res.state);
      setSchemes(res.schemes);
      setSlotPaths(res.slotPaths);
      setSelectedScheme(res.state.active_scheme);
      setPreviewRev((r) => r + 1);
      notify('Reloaded Windows cursor state & SPI_SETCURSORS');
    } catch (e) {
      notify((e as Error).message, 'error');
    }
  };

  const handleResetAll = async () => {
    try {
      const res = await invoke<{ state: CursorState; schemes: CursorScheme[]; slotPaths: string[] }>('reset_all_tweaks');
      setState(res.state);
      setSchemes(res.schemes);
      setSlotPaths(res.slotPaths);
      setPreviewRev((r) => r + 1);
      notify('Restored all pointer tweaks to stock Windows defaults');
    } catch (e) {
      notify((e as Error).message, 'error');
    }
  };

  const familyOptions = useMemo(() => {
    const s = new Set<string>(['All']);
    catalog.forEach((c) => s.add(c.family));
    return Array.from(s);
  }, [catalog]);

  const filteredCatalog = useMemo(() => {
    const q = skinSearch.trim().toLowerCase();
    return catalog.filter((item) => {
      if (seriesFilter !== 'All' && item.series !== seriesFilter) return false;
      if (familyFilter !== 'All' && item.family !== familyFilter) return false;
      if (!q) return true;
      return (
        item.name.toLowerCase().includes(q) ||
        item.family.toLowerCase().includes(q) ||
        item.colorway.toLowerCase().includes(q) ||
        item.series.toLowerCase().includes(q) ||
        item.description.toLowerCase().includes(q)
      );
    });
  }, [catalog, familyFilter, seriesFilter, skinSearch]);

  const handlePickLocalZip = async () => {
    try {
      setBusyPackId('local-zip');
      const res = await invoke<{
        cancelled?: boolean;
        installed?: boolean;
        name?: string;
        count?: number;
        zipPath?: string;
        packs?: ZipPackInfo[];
        state?: CursorState;
        schemes?: CursorScheme[];
        slotPaths?: string[];
      }>('pick_and_inspect_zip');
      if (res.cancelled) return;
      if (res.installed && res.state && res.schemes && res.slotPaths) {
        setState(res.state);
        setSchemes(res.schemes);
        setSlotPaths(res.slotPaths);
        setSelectedScheme(res.state.active_scheme);
        setPreviewRev((r) => r + 1);
        notify(`Installed ZIP skin "${res.name}" (${res.count}/17 slots applied!)`);
      } else if (res.zipPath && res.packs) {
        setZipDialog({ zipPath: res.zipPath, packs: res.packs });
      }
    } catch (e) {
      notify((e as Error).message, 'error');
    } finally {
      setBusyPackId(null);
    }
  };

  const handleInstallZipSubdir = async (zipPath: string, subdir: string) => {
    try {
      setBusyPackId(`zip:${subdir}`);
      const res = await invoke<{
        name: string;
        count: number;
        state: CursorState;
        schemes: CursorScheme[];
        slotPaths: string[];
      }>('install_local_zip', { zipPath, subdir });
      setState(res.state);
      setSchemes(res.schemes);
      setSlotPaths(res.slotPaths);
      setSelectedScheme(res.state.active_scheme);
      setPreviewRev((r) => r + 1);
      setZipDialog(null);
      notify(`Installed "${res.name}" from ZIP (${res.count}/17 slots applied!)`);
    } catch (e) {
      notify((e as Error).message, 'error');
    } finally {
      setBusyPackId(null);
    }
  };

  const handleInstallRemoteZip = async () => {
    if (!remoteZipUrl.trim()) {
      notify('Enter a direct HTTPS .zip cursor URL first.', 'warning');
      return;
    }
    try {
      setBusyPackId('remote-zip');
      const res = await invoke<{
        name: string;
        count: number;
        state: CursorState;
        schemes: CursorScheme[];
        slotPaths: string[];
      }>('install_remote_zip', { url: remoteZipUrl.trim() });
      setState(res.state);
      setSchemes(res.schemes);
      setSlotPaths(res.slotPaths);
      setSelectedScheme(res.state.active_scheme);
      setPreviewRev((r) => r + 1);
      setRemoteZipUrl('');
      notify(`Downloaded & applied "${res.name}" (${res.count}/17 slots)!`);
    } catch (e) {
      notify((e as Error).message, 'error');
    } finally {
      setBusyPackId(null);
    }
  };

  const handleInstallCrossPack = async (item: SkinCatalogItem) => {
    try {
      setBusyPackId(item.id);
      setDlProgress({ packId: item.id, done: 0, total: 17, file: 'connecting...' });
      const res = await invoke<{
        name: string;
        count: number;
        state: CursorState;
        schemes: CursorScheme[];
        slotPaths: string[];
      }>('install_cross_pack', { packId: item.id });
      setState(res.state);
      setSchemes(res.schemes);
      setSlotPaths(res.slotPaths);
      setSelectedScheme(res.state.active_scheme);
      setPreviewRev((r) => r + 1);
      notify(`Installed & applied "${res.name}" (${res.count}/17 cursors)!`);
    } catch (e) {
      notify((e as Error).message, 'error');
    } finally {
      setBusyPackId(null);
      setDlProgress(null);
    }
  };

  const pushChrdConfig = async (m: number, sp: number, szIdx: number, outl: boolean) => {
    setChrdModeIdx(m);
    setChrdSpeedIdx(sp);
    setChrdSizeIdx(szIdx);
    setChrdOutline(outl);
    try {
      const res = await invoke<{ snapshot: ChrdSnapshot }>('chrd_update_config', {
        modeIndex: m,
        speedIndex: sp,
        sizePx: CHRD_SIZES[szIdx]?.px ?? 0,
        outline: outl,
      });
      setChrdSnap(res.snapshot);
    } catch (e) {
      notify((e as Error).message, 'error');
    }
  };

  const shellBg = isDark
    ? backdrop === 'acrylic'
      ? 'radial-gradient(circle at 12% 8%, rgba(40, 118, 224, 0.16), transparent 44%), rgba(18, 20, 27, 0.84)'
      : backdrop === 'mica_alt'
        ? 'radial-gradient(circle at 10% 6%, rgba(56, 189, 248, 0.12), transparent 46%), rgba(16, 18, 24, 0.96)'
        : 'radial-gradient(circle at 10% 6%, rgba(45, 130, 230, 0.11), transparent 42%), rgba(20, 22, 29, 0.96)'
    : backdrop === 'acrylic'
      ? 'radial-gradient(circle at 12% 8%, rgba(56, 189, 248, 0.14), transparent 44%), rgba(242, 245, 250, 0.88)'
      : 'radial-gradient(circle at 10% 6%, rgba(14, 165, 233, 0.09), transparent 42%), rgba(243, 245, 249, 0.96)';

  if (!boot || !state) {
    return (
      <FluentProvider theme={fluentTheme} style={{ background: shellBg, width: '100%', height: '100%' }}>
        <div className={styles.loadingCenter}>
          <Spinner size="large" label='Loading WCH v2.0 "Logarithm"...' />
        </div>
      </FluentProvider>
    );
  }

  const speedMult = mouseSpeedMultiplier(state.mouse_speed);
  const busyStep = animPaused ? 6 : animTick % 48;
  const chrdRoleName = ['busy', 'working', 'busy', 'link', 'help'][chrdModeIdx] ?? 'busy';
  const chrdPhase = animPaused ? 0.22 : ((animTick % 36) / 36).toFixed(3);

  const navItems: Array<{ id: PageId; label: string; icon: React.ReactElement }> = [
    { id: 'tweaks', label: 'Pointer & Precision', icon: <Cursor20Regular /> },
    { id: 'effects', label: 'Effects & X-Mouse', icon: <Sparkle20Regular /> },
    { id: 'schemes', label: 'Schemes & 17 Slots', icon: <FolderOpen20Regular /> },
    { id: 'skins', label: 'Skins & Cross Series', icon: <CloudArrowDown20Regular /> },
    { id: 'lab', label: '.cur / .ani FPS Lab', icon: <Code20Regular /> },
    { id: 'chrd', label: 'CHRD 144Hz+ VSync', icon: <Flash20Regular /> },
  ];

  const backdropLabel = backdrop === 'mica' ? 'Mica' : backdrop === 'mica_alt' ? 'Mica Alt' : 'Acrylic';
  const themeLabel = themeMode === 'system' ? 'System' : themeMode === 'dark' ? 'Dark' : 'Light';
  const themeIcon =
    themeMode === 'dark' ? <WeatherMoon20Regular /> : themeMode === 'light' ? <WeatherSunny20Regular /> : <Desktop20Regular />;

  return (
    <FluentProvider theme={fluentTheme} style={{ background: shellBg, width: '100%', height: '100%' }}>
      <Toaster toasterId={toasterId} position="bottom-end" />

      <div className={styles.shell}>
        {/* Custom Windows 11 Title Bar */}
        <header className={styles.titlebar}>
          <div
            className={styles.dragRegion}
            onMouseDown={(e) => {
              if (e.button === 0 && e.detail === 1) {
                invoke('window_action', { action: 'drag' }).catch(() => {});
              }
            }}
            onDoubleClick={() => invoke('window_action', { action: 'toggle_maximize' }).catch(() => {})}
          >
            <img src="/icon.png" alt="WCH v2.0 Logarithm icon" className={styles.titleLogo} />
            <Text weight="semibold" size={300}>
              WCH
            </Text>
            <Badge appearance="tint" color="brand" size="small">
              v{boot.version} · {boot.codename}
            </Badge>
            <Badge appearance="outline" color="informative" size="small">
              {state.active_scheme}
            </Badge>
          </div>

          <div className={styles.titleControls}>
            <Tooltip content="Open Windows Additional Cursor Settings (main.cpl → Pointers)" relationship="label">
              <Button
                size="small"
                appearance="subtle"
                icon={<Settings20Regular />}
                onClick={() => openWinSettings('additional', 'Additional Cursor Settings (main.cpl)')}
              >
                Win Pointers
              </Button>
            </Tooltip>
            <Tooltip content="Switch Windows 11 SystemBackdrop: Mica Base / Mica Alt / Desktop Acrylic" relationship="label">
              <Button size="small" appearance="subtle" icon={<Layer20Regular />} onClick={cycleBackdrop}>
                {backdropLabel}
              </Button>
            </Tooltip>
            <Tooltip
              content={`Switch theme: System (${systemDark ? 'Dark' : 'Light'}) / Dark / Light`}
              relationship="label"
            >
              <Button size="small" appearance="subtle" icon={themeIcon} onClick={cycleTheme}>
                {themeLabel}
              </Button>
            </Tooltip>
          </div>

          <div className={styles.captionGroup}>
            <button
              type="button"
              className={styles.captionBtn}
              aria-label="Minimize window"
              onClick={() => invoke('window_action', { action: 'minimize' }).catch(() => {})}
            >
              <Subtract16Regular />
            </button>
            <button
              type="button"
              className={styles.captionBtn}
              aria-label="Maximize or restore window"
              onClick={() => invoke('window_action', { action: 'toggle_maximize' }).catch(() => {})}
            >
              <Maximize16Regular />
            </button>
            <button
              type="button"
              className={mergeClasses(styles.captionBtn, styles.captionClose)}
              aria-label="Close WCH"
              onClick={() => invoke('window_action', { action: 'close' }).catch(() => {})}
            >
              <Dismiss16Regular />
            </button>
          </div>
        </header>

        {/* Main Workspace: Sidebar Navigation + Fluent Content Stage */}
        <div className={styles.body}>
          <aside className={styles.sidebar}>
            <nav aria-label="Primary" className={styles.navList}>
              {navItems.map((item) => {
                const active = page === item.id;
                return (
                  <Button
                    key={item.id}
                    appearance="subtle"
                    icon={item.icon}
                    aria-current={active ? 'page' : undefined}
                    className={mergeClasses(styles.navBtn, active && styles.navBtnActive)}
                    onClick={() => setPage(item.id)}
                  >
                    {item.label}
                  </Button>
                );
              })}
            </nav>

            {/* Live Active Cursor Telemetry Card */}
            <Card className={mergeClasses(styles.liveCard, 'wch-hover-lift')}>
              <div className={styles.liveHeader}>
                <div style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
                  <span
                    className={mergeClasses('wch-live-dot', animPaused && 'is-paused')}
                    style={{ backgroundColor: tokens.colorBrandForeground1 }}
                    aria-hidden="true"
                  />
                  <Text size={100} weight="semibold" style={{ letterSpacing: '0.06em', opacity: 0.78 }}>
                    LIVE POINTER
                  </Text>
                </div>
                <Tooltip content={animPaused ? 'Resume live preview animation' : 'Pause live preview animation'} relationship="label">
                  <Button
                    size="small"
                    appearance="subtle"
                    icon={animPaused ? <Play16Regular /> : <Pause16Regular />}
                    aria-label={animPaused ? 'Resume live preview' : 'Pause live preview'}
                    onClick={() => setAnimPaused((p) => !p)}
                  />
                </Tooltip>
              </div>

              <div className={styles.liveStage}>
                <img
                  src={`/preview/slot?idx=0&step=0&size=76&rev=${previewRev}`}
                  alt="Active Windows Normal Select cursor"
                  className={styles.liveImg}
                />
                <img
                  src={`/preview/slot?idx=3&step=${busyStep}&size=76&rev=${previewRev}`}
                  alt="Active Windows Busy animated cursor"
                  className={styles.liveImg}
                />
              </div>

              <Text size={200} align="center" style={{ color: tokens.colorNeutralForeground2 }}>
                {state.cursor_base_size}px · {state.mouse_speed}/20 ({speedMult.toFixed(2)}×) · Hover {state.hover_time_ms}ms
              </Text>

              <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 6 }}>
                <Tooltip content="Reload SPI_SETCURSORS and re-read Registry values" relationship="description">
                  <Button size="small" icon={<ArrowClockwise20Regular />} onClick={handleRefreshAll}>
                    Reload
                  </Button>
                </Tooltip>
                <Tooltip content="Restore all hidden pointer tweaks to stock Windows defaults" relationship="description">
                  <Button size="small" icon={<ArrowReset20Regular />} onClick={handleResetAll}>
                    Reset All
                  </Button>
                </Tooltip>
              </div>
            </Card>
          </aside>

          {/* Main Scrollable Content Stage */}
          <div className={styles.stageOuter}>
            <main
              className={mergeClasses(styles.stageSurface, 'wch-scroll')}
              style={{ backgroundColor: tokens.colorNeutralBackground2 }}
            >
              {/* ==================== PAGE 1: POINTER & PRECISION ==================== */}
              {page === 'tweaks' && (
                <div key="tweaks" className={mergeClasses(styles.pageStack, 'wch-page-enter')}>
                  <div className={styles.pageHeader}>
                    <Title2 as="h1">Pointer &amp; Precision Tweaks</Title2>
                    <Text size={300} style={{ color: tokens.colorNeutralForeground2 }}>
                      Exact 1px cursor sizing, true 1:1 raw mouse gain, SmoothMouse acceleration curves, and hidden SPI hover/double-click tolerances.
                    </Text>
                  </div>

                  {/* Exact Cursor Base Size */}
                  <Card className={styles.card}>
                    <div className={styles.cardHeaderRow}>
                      <div>
                        <Text weight="semibold" size={400} block>
                          Exact Cursor Base Size (16–256 px)
                        </Text>
                        <Text size={200} style={{ color: tokens.colorNeutralForeground2 }}>
                          Windows Settings locks you to coarse 16px jumps starting at 32px. Writes CursorBaseSize directly.
                        </Text>
                      </div>
                      <Badge appearance="tint" color="brand" size="large">
                        {state.cursor_base_size} px
                      </Badge>
                    </div>
                    <Slider
                      min={16}
                      max={256}
                      step={1}
                      value={state.cursor_base_size}
                      aria-label="Exact cursor base size in pixels"
                      onChange={(_, d) => {
                        const px = Math.round(d.value);
                        setState((s) => (s ? { ...s, cursor_base_size: px } : s));
                        invoke('set_cursor_size', { px }).catch(() => {});
                      }}
                    />
                    <div className={styles.presetRow}>
                      {[
                        { px: 24, lbl: '24 px (Mini)' },
                        { px: 32, lbl: '32 px (Default)' },
                        { px: 48, lbl: '48 px (1.5×)' },
                        { px: 64, lbl: '64 px (2× HD)' },
                        { px: 96, lbl: '96 px (3×)' },
                        { px: 128, lbl: '128 px (4×)' },
                      ].map((p) => (
                        <Button
                          key={p.px}
                          size="small"
                          appearance={state.cursor_base_size === p.px ? 'primary' : 'secondary'}
                          onClick={() => {
                            setState((s) => (s ? { ...s, cursor_base_size: p.px } : s));
                            invoke('set_cursor_size', { px: p.px })
                              .then(() => notify(`Cursor base size → ${p.px} px`))
                              .catch(() => {});
                          }}
                        >
                          {p.lbl}
                        </Button>
                      ))}
                    </div>
                  </Card>

                  {/* Pointer Speed & Curve Graph */}
                  <Card className={styles.card}>
                    <div className={styles.curveGrid}>
                      <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
                        <div className={styles.cardHeaderRow}>
                          <div>
                            <Text weight="semibold" size={400} block>
                              Pointer Speed &amp; True 1:1 Gain
                            </Text>
                            <Text size={200} style={{ color: tokens.colorNeutralForeground2 }}>
                              Notch 10/20 (classic 6/11) = exact 1.000× pixel-for-pixel movement.
                            </Text>
                          </div>
                          <Badge appearance="tint" color="brand" size="large">
                            {state.mouse_speed}/20 · {speedMult.toFixed(3)}×
                          </Badge>
                        </div>

                        <Slider
                          min={1}
                          max={20}
                          step={1}
                          value={state.mouse_speed}
                          aria-label="Pointer speed multiplier"
                          onChange={(_, d) => {
                            const sp = Math.round(d.value);
                            setState((s) => (s ? { ...s, mouse_speed: sp } : s));
                            invoke('set_mouse_speed', { speed: sp }).catch(() => {});
                          }}
                        />

                        <div className={styles.cardHeaderRow}>
                          <Switch
                            checked={state.enhance_precision}
                            label="Enhance Pointer Precision (OS Acceleration)"
                            onChange={(_, d) => {
                              setState((s) => (s ? { ...s, enhance_precision: d.checked } : s));
                              invoke('set_mouse_accel', { enabled: d.checked })
                                .then(() => notify(`OS Acceleration: ${d.checked ? 'ON' : 'OFF (Raw)'}`))
                                .catch(() => {});
                            }}
                          />
                          <Button
                            size="small"
                            appearance="primary"
                            icon={<CursorClick20Regular />}
                            onClick={async () => {
                              const r = await invoke<{ state: CursorState }>('apply_raw_1to1');
                              setState(r.state);
                              notify('Applied True 1:1 Raw Input (10/20 + Linear Curve)');
                            }}
                          >
                            Set Raw 1:1
                          </Button>
                        </div>

                        <div className={styles.formRow}>
                          <Label htmlFor="curve-dropdown">SmoothMouse:</Label>
                          <Dropdown
                            id="curve-dropdown"
                            value={CURVE_OPTIONS[CURVE_INDEX_MAP[state.curve_preset]]}
                            selectedOptions={[String(CURVE_INDEX_MAP[state.curve_preset])]}
                            onOptionSelect={async (_, d) => {
                              const idx = Number(d.optionValue ?? 0);
                              const r = await invoke<{ preset: CursorState['curve_preset'] }>('apply_curve_preset', { index: idx });
                              setState((s) => (s ? { ...s, curve_preset: r.preset } : s));
                              notify('Updated SmoothMouseX/YCurve in Registry');
                            }}
                          >
                            {CURVE_OPTIONS.map((opt, idx) => (
                              <Option key={opt} value={String(idx)}>
                                {opt}
                              </Option>
                            ))}
                          </Dropdown>
                        </div>
                      </div>

                      <div className={styles.previewBox}>
                        <Text size={100} weight="semibold" style={{ letterSpacing: '0.06em', opacity: 0.78 }}>
                          SMOOTHMOUSE X → Y CURVE
                        </Text>
                        <CurveCanvas
                          preset={state.curve_preset}
                          enhanceOn={state.enhance_precision}
                          isDark={isDark}
                          paused={animPaused}
                        />
                      </div>
                    </div>
                  </Card>

                  {/* Hover & Double-Click Hidden SPI */}
                  <div className={styles.twoCol}>
                    <Card className={styles.card}>
                      <div>
                        <Text weight="semibold" size={400} block>
                          Hover Activation (Hidden SPI)
                        </Text>
                        <Text size={200} style={{ color: tokens.colorNeutralForeground2 }}>
                          Tooltip &amp; taskbar hover delay + box tolerance.
                        </Text>
                      </div>
                      <div className={styles.sliderRow}>
                        <Text size={200}>Hover Delay</Text>
                        <Text size={200} weight="semibold" style={{ color: tokens.colorBrandForeground1 }}>
                          {state.hover_time_ms} ms
                        </Text>
                      </div>
                      <Slider
                        min={50}
                        max={1500}
                        step={10}
                        value={state.hover_time_ms}
                        aria-label="Hover activation delay in milliseconds"
                        onChange={(_, d) => {
                          const ms = Math.round(d.value);
                          setState((s) => (s ? { ...s, hover_time_ms: ms } : s));
                          invoke('set_hover', { width: state.hover_width, height: state.hover_height, ms }).catch(() => {});
                        }}
                      />
                      <div className={styles.sliderRow}>
                        <Text size={200}>Hover Box Size (W × H)</Text>
                        <Text size={200} weight="semibold" style={{ color: tokens.colorBrandForeground1 }}>
                          {state.hover_width} × {state.hover_height} px
                        </Text>
                      </div>
                      <Slider
                        min={1}
                        max={32}
                        step={1}
                        value={state.hover_width}
                        aria-label="Hover box tolerance in pixels"
                        onChange={(_, d) => {
                          const px = Math.round(d.value);
                          setState((s) => (s ? { ...s, hover_width: px, hover_height: px } : s));
                          invoke('set_hover', { width: px, height: px, ms: state.hover_time_ms }).catch(() => {});
                        }}
                      />
                    </Card>

                    <Card className={styles.card}>
                      <div>
                        <Text weight="semibold" size={400} block>
                          Double-Click Exact Timing &amp; Box
                        </Text>
                        <Text size={200} style={{ color: tokens.colorNeutralForeground2 }}>
                          Exact millisecond window &amp; max drift distance.
                        </Text>
                      </div>
                      <div className={styles.sliderRow}>
                        <Text size={200}>Interval</Text>
                        <Text size={200} weight="semibold" style={{ color: tokens.colorBrandForeground1 }}>
                          {state.double_click_ms} ms
                        </Text>
                      </div>
                      <Slider
                        min={100}
                        max={900}
                        step={10}
                        value={state.double_click_ms}
                        aria-label="Double-click interval in milliseconds"
                        onChange={(_, d) => {
                          const ms = Math.round(d.value);
                          setState((s) => (s ? { ...s, double_click_ms: ms } : s));
                          invoke('set_double_click', { ms, width: state.double_click_width, height: state.double_click_height }).catch(() => {});
                        }}
                      />
                      <div className={styles.sliderRow}>
                        <Text size={200}>Tolerance Box (W × H)</Text>
                        <Text size={200} weight="semibold" style={{ color: tokens.colorBrandForeground1 }}>
                          {state.double_click_width} × {state.double_click_height} px
                        </Text>
                      </div>
                      <Slider
                        min={1}
                        max={32}
                        step={1}
                        value={state.double_click_width}
                        aria-label="Double-click drift tolerance in pixels"
                        onChange={(_, d) => {
                          const px = Math.round(d.value);
                          setState((s) => (s ? { ...s, double_click_width: px, double_click_height: px } : s));
                          invoke('set_double_click', { ms: state.double_click_ms, width: px, height: px }).catch(() => {});
                        }}
                      />
                    </Card>
                  </div>

                  {/* Windows Native Additional Cursor Settings Launcher */}
                  <Card className={styles.card}>
                    <div className={styles.cardHeaderRow}>
                      <div>
                        <Text weight="semibold" size={400} block>
                          Windows Native Cursor Settings
                        </Text>
                        <Text size={200} style={{ color: tokens.colorNeutralForeground2 }}>
                          Jump straight to Windows Additional Cursor Settings (classic main.cpl Pointers) or Windows 11 Accessibility settings.
                        </Text>
                      </div>
                    </div>
                    <div className={styles.presetRow}>
                      <Button
                        appearance="primary"
                        icon={<Open16Regular />}
                        onClick={() => openWinSettings('additional', 'Additional Cursor Settings (main.cpl → Pointers)')}
                      >
                        Additional Cursor Settings (main.cpl)
                      </Button>
                      <Button
                        icon={<Open16Regular />}
                        onClick={() => openWinSettings('win11_pointer', 'Windows 11 Pointer & Touch Settings')}
                      >
                        Win11 Mouse Pointer &amp; Touch
                      </Button>
                      <Button
                        icon={<Open16Regular />}
                        onClick={() => openWinSettings('win11_mouse', 'Windows 11 Mouse Settings')}
                      >
                        Win11 Mouse Settings
                      </Button>
                      <Button
                        icon={<FolderOpen20Regular />}
                        onClick={() => openWinSettings('cursors_folder', 'Local Cursors Folder')}
                      >
                        Open %LOCALAPPDATA%\Cursors
                      </Button>
                    </div>
                  </Card>
                </div>
              )}

              {/* ==================== PAGE 2: EFFECTS & X-MOUSE ==================== */}
              {page === 'effects' && (
                <div key="effects" className={mergeClasses(styles.pageStack, 'wch-page-enter')}>
                  <div className={styles.pageHeader}>
                    <Title2 as="h1">Effects, Visibility &amp; X-Mouse</Title2>
                    <Text size={300} style={{ color: tokens.colorNeutralForeground2 }}>
                      Unlock extended pointer trails (up to 15), Linux-style Focus-Follows-Mouse, exact ClickLock timing, and horizontal scroll tilt.
                    </Text>
                  </div>

                  <Card className={styles.card}>
                    <Text weight="semibold" size={400}>
                      Visual &amp; Pointer Ergonomics
                    </Text>
                    <div className={styles.switchGrid}>
                      <Switch
                        checked={state.cursor_shadow}
                        label="Pointer Drop Shadow (SPI_SETCURSORSHADOW)"
                        onChange={(_, d) => {
                          setState((s) => (s ? { ...s, cursor_shadow: d.checked } : s));
                          invoke('set_cursor_shadow', { enabled: d.checked }).catch(() => {});
                        }}
                      />
                      <Switch
                        checked={state.mouse_sonar}
                        label="Ctrl-Key Sonar Ping (Locate Pointer)"
                        onChange={(_, d) => {
                          setState((s) => (s ? { ...s, mouse_sonar: d.checked } : s));
                          invoke('set_mouse_sonar', { enabled: d.checked }).catch(() => {});
                        }}
                      />
                      <Switch
                        checked={state.mouse_vanish}
                        label="Hide Pointer While Typing"
                        onChange={(_, d) => {
                          setState((s) => (s ? { ...s, mouse_vanish: d.checked } : s));
                          invoke('set_mouse_vanish', { enabled: d.checked }).catch(() => {});
                        }}
                      />
                      <Switch
                        checked={state.snap_to_default}
                        label="Snap To Default Dialog Button"
                        onChange={(_, d) => {
                          setState((s) => (s ? { ...s, snap_to_default: d.checked } : s));
                          invoke('set_snap_to_default', { enabled: d.checked }).catch(() => {});
                        }}
                      />
                      <Switch
                        checked={state.contact_viz}
                        label="Touch Contact Visualization"
                        onChange={(_, d) => {
                          setState((s) => (s ? { ...s, contact_viz: d.checked } : s));
                          invoke('set_touch_viz', { contact: d.checked, gesture: state.gesture_viz }).catch(() => {});
                        }}
                      />
                      <Switch
                        checked={state.gesture_viz}
                        label="Pen & Touch Gesture Feedback"
                        onChange={(_, d) => {
                          setState((s) => (s ? { ...s, gesture_viz: d.checked } : s));
                          invoke('set_touch_viz', { contact: state.contact_viz, gesture: d.checked }).catch(() => {});
                        }}
                      />
                    </div>
                    <Divider />
                    <div className={styles.sliderRow}>
                      <Text size={200}>Extended Pointer Trails (0 = Off, 2–15 — Windows UI stops at 7!)</Text>
                      <Text size={200} weight="semibold" style={{ color: tokens.colorBrandForeground1 }}>
                        {state.mouse_trails < 2 ? 'Off (0)' : `${state.mouse_trails} trails`}
                      </Text>
                    </div>
                    <Slider
                      min={0}
                      max={15}
                      step={1}
                      value={state.mouse_trails}
                      aria-label="Extended pointer trails count"
                      onChange={(_, d) => {
                        const raw = Math.round(d.value);
                        const v = raw === 1 ? 2 : raw;
                        setState((s) => (s ? { ...s, mouse_trails: v } : s));
                        invoke('set_mouse_trails', { count: v }).catch(() => {});
                      }}
                    />
                  </Card>

                  <Card className={styles.card}>
                    <div>
                      <Text weight="semibold" size={400} block>
                        X-Mouse Focus-Follows-Mouse (Hidden Win32 Feature)
                      </Text>
                      <Text size={200} style={{ color: tokens.colorNeutralForeground2 }}>
                        Focus windows automatically simply by hovering over them — ideal for multi-monitor &amp; tiling workflows.
                      </Text>
                    </div>
                    <div style={{ display: 'flex', flexWrap: 'wrap', gap: 20 }}>
                      <Switch
                        checked={state.xmouse_tracking}
                        label="Enable Focus-Follows-Mouse"
                        onChange={(_, d) => {
                          setState((s) => (s ? { ...s, xmouse_tracking: d.checked } : s));
                          invoke('set_xmouse', {
                            tracking: d.checked,
                            autoraise: state.xmouse_autoraise,
                            delayMs: state.xmouse_delay_ms,
                          }).catch(() => {});
                        }}
                      />
                      <Switch
                        checked={state.xmouse_autoraise}
                        label="Auto-Raise Focused Window to Front"
                        onChange={(_, d) => {
                          setState((s) => (s ? { ...s, xmouse_autoraise: d.checked } : s));
                          invoke('set_xmouse', {
                            tracking: state.xmouse_tracking,
                            autoraise: d.checked,
                            delayMs: state.xmouse_delay_ms,
                          }).catch(() => {});
                        }}
                      />
                    </div>
                    <div className={styles.sliderRow}>
                      <Text size={200}>Focus Activation Delay</Text>
                      <Text size={200} weight="semibold" style={{ color: tokens.colorBrandForeground1 }}>
                        {state.xmouse_delay_ms} ms
                      </Text>
                    </div>
                    <Slider
                      min={0}
                      max={1000}
                      step={25}
                      value={state.xmouse_delay_ms}
                      aria-label="X-Mouse focus activation delay in milliseconds"
                      onChange={(_, d) => {
                        const ms = Math.round(d.value);
                        setState((s) => (s ? { ...s, xmouse_delay_ms: ms } : s));
                        invoke('set_xmouse', {
                          tracking: state.xmouse_tracking,
                          autoraise: state.xmouse_autoraise,
                          delayMs: ms,
                        }).catch(() => {});
                      }}
                    />
                  </Card>

                  <div className={styles.twoCol}>
                    <Card className={styles.card}>
                      <Text weight="semibold" size={400}>
                        ClickLock Exact Duration
                      </Text>
                      <Switch
                        checked={state.click_lock}
                        label="Enable ClickLock (Drag without holding)"
                        onChange={(_, d) => {
                          setState((s) => (s ? { ...s, click_lock: d.checked } : s));
                          invoke('set_click_lock', { enabled: d.checked, ms: state.click_lock_ms }).catch(() => {});
                        }}
                      />
                      <div className={styles.sliderRow}>
                        <Text size={200}>Hold Time</Text>
                        <Text size={200} weight="semibold" style={{ color: tokens.colorBrandForeground1 }}>
                          {state.click_lock_ms} ms
                        </Text>
                      </div>
                      <Slider
                        min={200}
                        max={2500}
                        step={50}
                        value={state.click_lock_ms}
                        aria-label="ClickLock hold duration in milliseconds"
                        onChange={(_, d) => {
                          const ms = Math.round(d.value);
                          setState((s) => (s ? { ...s, click_lock_ms: ms } : s));
                          invoke('set_click_lock', { enabled: state.click_lock, ms }).catch(() => {});
                        }}
                      />
                    </Card>

                    <Card className={styles.card}>
                      <Text weight="semibold" size={400}>
                        Wheel Scroll Lines &amp; Horizontal Tilt
                      </Text>
                      <div className={styles.sliderRow}>
                        <Text size={200}>Vertical Lines per Notch</Text>
                        <Text size={200} weight="semibold" style={{ color: tokens.colorBrandForeground1 }}>
                          {state.wheel_scroll_lines} lines
                        </Text>
                      </div>
                      <Slider
                        min={1}
                        max={20}
                        step={1}
                        value={state.wheel_scroll_lines}
                        aria-label="Vertical wheel scroll lines"
                        onChange={(_, d) => {
                          const l = Math.round(d.value);
                          setState((s) => (s ? { ...s, wheel_scroll_lines: l } : s));
                          invoke('set_wheel_scroll', { lines: l, chars: state.wheel_scroll_chars }).catch(() => {});
                        }}
                      />
                      <div className={styles.sliderRow}>
                        <Text size={200}>Horizontal Tilt Chars (Hidden SPI)</Text>
                        <Text size={200} weight="semibold" style={{ color: tokens.colorBrandForeground1 }}>
                          {state.wheel_scroll_chars} chars
                        </Text>
                      </div>
                      <Slider
                        min={1}
                        max={20}
                        step={1}
                        value={state.wheel_scroll_chars}
                        aria-label="Horizontal tilt characters"
                        onChange={(_, d) => {
                          const c = Math.round(d.value);
                          setState((s) => (s ? { ...s, wheel_scroll_chars: c } : s));
                          invoke('set_wheel_scroll', { lines: state.wheel_scroll_lines, chars: c }).catch(() => {});
                        }}
                      />
                    </Card>
                  </div>
                </div>
              )}

              {/* ==================== PAGE 3: SCHEMES & 17 SLOTS ==================== */}
              {page === 'schemes' && (
                <div key="schemes" className={mergeClasses(styles.pageStack, 'wch-page-enter')}>
                  <div className={styles.pageHeader}>
                    <Title2 as="h1">Cursor Schemes &amp; 17-Slot Manager</Title2>
                    <Text size={300} style={{ color: tokens.colorNeutralForeground2 }}>
                      Switch schemes instantly, import folder or .zip packs without UAC, inspect individual slots, or launch Windows Additional Cursor Settings.
                    </Text>
                  </div>

                  <Card className={styles.card}>
                    <div className={styles.cardHeaderRow}>
                      <Text weight="semibold" size={400}>
                        Installed Windows Cursor Schemes
                      </Text>
                      <Button
                        size="small"
                        appearance="subtle"
                        icon={<Open16Regular />}
                        onClick={() => openWinSettings('additional', 'Additional Cursor Settings (main.cpl)')}
                      >
                        Additional Cursor Settings
                      </Button>
                    </div>

                    <div style={{ display: 'flex', flexWrap: 'wrap', gap: 8 }}>
                      <Dropdown
                        style={{ flex: 1, minWidth: 220 }}
                        aria-label="Installed cursor schemes"
                        value={selectedScheme || '(Select scheme)'}
                        selectedOptions={[selectedScheme]}
                        onOptionSelect={(_, d) => setSelectedScheme(d.optionValue ?? '')}
                      >
                        {schemes.map((sc) => (
                          <Option key={sc.name} value={sc.name}>
                            {`${sc.name}${sc.is_user ? ' [User]' : ''}`}
                          </Option>
                        ))}
                      </Dropdown>

                      <Button
                        appearance="primary"
                        onClick={async () => {
                          if (!selectedScheme) return;
                          try {
                            const r = await invoke<{ state: CursorState; slotPaths: string[] }>('apply_scheme', {
                              name: selectedScheme,
                            });
                            setState(r.state);
                            setSlotPaths(r.slotPaths);
                            setPreviewRev((x) => x + 1);
                            notify(`Applied scheme "${selectedScheme}"`);
                          } catch (e) {
                            notify((e as Error).message, 'error');
                          }
                        }}
                      >
                        Apply Scheme
                      </Button>

                      <Button
                        icon={<FolderOpen20Regular />}
                        onClick={async () => {
                          try {
                            const r = await invoke<{
                              cancelled?: boolean;
                              name?: string;
                              count?: number;
                              state?: CursorState;
                              schemes?: CursorScheme[];
                              slotPaths?: string[];
                            }>('import_folder');
                            if (!r.cancelled && r.state && r.schemes && r.slotPaths) {
                              setState(r.state);
                              setSchemes(r.schemes);
                              setSlotPaths(r.slotPaths);
                              setSelectedScheme(r.state.active_scheme);
                              setPreviewRev((x) => x + 1);
                              notify(`Imported "${r.name}" (${r.count}/17 slots applied!)`);
                            }
                          } catch (e) {
                            notify((e as Error).message, 'error');
                          }
                        }}
                      >
                        Import Folder...
                      </Button>

                      <Button icon={<Archive20Regular />} onClick={handlePickLocalZip}>
                        Import .zip...
                      </Button>

                      <Button
                        onClick={async () => {
                          const r = await invoke<{ state: CursorState; slotPaths: string[] }>('restore_default_scheme');
                          setState(r.state);
                          setSlotPaths(r.slotPaths);
                          setSelectedScheme(r.state.active_scheme);
                          setPreviewRev((x) => x + 1);
                          notify('Restored Windows Default cursor scheme');
                        }}
                      >
                        Windows Default
                      </Button>
                    </div>
                  </Card>

                  <Card className={styles.card}>
                    <div className={styles.cardHeaderRow}>
                      <Text weight="semibold" size={400}>
                        Active 17 Cursor Slots (Live Light | Dark Split Preview)
                      </Text>
                      <Text size={200} style={{ color: tokens.colorNeutralForeground2 }}>
                        Select any Windows role to inspect or replace
                      </Text>
                    </div>

                    <div style={{ display: 'grid', gridTemplateColumns: '1fr 200px', gap: 18, alignItems: 'start' }}>
                      <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
                        <Dropdown
                          aria-label="Cursor slot role"
                          value={
                            roles[selectedSlot]
                              ? `${String(selectedSlot + 1).padStart(2, '0')}. ${roles[selectedSlot].display_name} (${roles[selectedSlot].reg_name})`
                              : '01. Normal Select (Arrow)'
                          }
                          selectedOptions={[String(selectedSlot)]}
                          onOptionSelect={(_, d) => setSelectedSlot(Number(d.optionValue ?? 0))}
                        >
                          {roles.map((r) => (
                            <Option key={r.reg_name} value={String(r.index)}>
                              {`${String(r.index + 1).padStart(2, '0')}. ${r.display_name} (${r.reg_name})`}
                            </Option>
                          ))}
                        </Dropdown>

                        <div className={mergeClasses(styles.monoBox, 'wch-mono wch-selectable')}>
                          {slotPaths[selectedSlot] || '(Windows System Default)'}
                        </div>

                        <div className={styles.presetRow}>
                          <Button
                            appearance="primary"
                            onClick={async () => {
                              try {
                                const r = await invoke<{ cancelled?: boolean; role?: string; slotPaths?: string[] }>(
                                  'replace_slot',
                                  { index: selectedSlot },
                                );
                                if (!r.cancelled && r.slotPaths) {
                                  setSlotPaths(r.slotPaths);
                                  setPreviewRev((x) => x + 1);
                                  notify(`Updated ${r.role} slot`);
                                }
                              } catch (e) {
                                notify((e as Error).message, 'error');
                              }
                            }}
                          >
                            Browse .cur / .ani...
                          </Button>

                          <Button
                            onClick={async () => {
                              const raw = slotPaths[selectedSlot];
                              if (!raw) {
                                notify('That slot uses Windows default (no custom path).', 'warning');
                                return;
                              }
                              try {
                                const r = await invoke<{ path: string; info: CursorInspection }>('lab_load_path', { path: raw });
                                setLabPath(r.path);
                                setLabInfo(r.info);
                                if (r.info.is_ani) setPatchJif(Math.min(10, Math.max(1, r.info.jif_rate)));
                                setPage('lab');
                              } catch (e) {
                                notify((e as Error).message, 'error');
                              }
                            }}
                          >
                            Open in .ani Lab
                          </Button>

                          <Button
                            onClick={async () => {
                              const r = await invoke<{ role: string; slotPaths: string[] }>('clear_slot', { index: selectedSlot });
                              setSlotPaths(r.slotPaths);
                              setPreviewRev((x) => x + 1);
                              notify(`Reset ${r.role} to Windows default`);
                            }}
                          >
                            Reset Slot
                          </Button>
                        </div>
                      </div>

                      <div className={styles.previewBox}>
                        <img
                          src={`/preview/slot?idx=${selectedSlot}&step=${busyStep}&size=120&rev=${previewRev}`}
                          alt={`Live preview of ${roles[selectedSlot]?.display_name ?? 'selected'} cursor`}
                          style={{ width: 120, height: 120, borderRadius: 8, display: 'block' }}
                        />
                        <Text size={200} weight="semibold">
                          {roles[selectedSlot]?.display_name ?? 'Normal Select'}
                        </Text>
                      </div>
                    </div>
                  </Card>
                </div>
              )}

              {/* ==================== PAGE 4: CURSOR SKINS (.ZIP & CROSS SERIES HUB) ==================== */}
              {page === 'skins' && (
                <div key="skins" className={mergeClasses(styles.pageStack, 'wch-page-enter')}>
                  <div className={styles.pageHeader}>
                    <div style={{ display: 'flex', alignItems: 'center', gap: 10, flexWrap: 'wrap' }}>
                      <Title2 as="h1">Cursor Skins &amp; Cross Series Hub</Title2>
                      <Badge appearance="tint" color="brand" size="medium">
                        {catalog.length} Official Cross Series Packs
                      </Badge>
                    </div>
                    <Text size={300} style={{ color: tokens.colorNeutralForeground2 }}>
                      Install any local or direct-URL .zip cursor skin, or download and apply any Cross Series pack directly from GitHub with zero UAC.
                    </Text>
                  </div>

                  {/* Local & Remote .zip Skin Installer */}
                  <Card className={styles.card}>
                    <div className={styles.cardHeaderRow}>
                      <div>
                        <Text weight="semibold" size={400} block>
                          Install Custom .zip Cursor Skin
                        </Text>
                        <Text size={200} style={{ color: tokens.colorNeutralForeground2 }}>
                          Supports single-pack or multi-pack .zip archives — auto-matches all 17 Windows roles into %LOCALAPPDATA%\Cursors.
                        </Text>
                      </div>
                      <Button
                        appearance="primary"
                        icon={<Archive20Regular />}
                        disabled={busyPackId !== null}
                        onClick={handlePickLocalZip}
                      >
                        {busyPackId === 'local-zip' ? 'Extracting...' : 'Browse Local .zip...'}
                      </Button>
                    </div>

                    <div style={{ display: 'flex', gap: 8 }}>
                      <Input
                        style={{ flex: 1 }}
                        placeholder="https://example.com/my-cursor-pack.zip"
                        aria-label="Direct HTTPS .zip cursor archive URL"
                        value={remoteZipUrl}
                        onChange={(_, d) => setRemoteZipUrl(d.value)}
                      />
                      <Button
                        icon={<ArrowDownload20Regular />}
                        disabled={busyPackId !== null}
                        onClick={handleInstallRemoteZip}
                      >
                        {busyPackId === 'remote-zip' ? 'Downloading...' : 'Download .zip URL'}
                      </Button>
                    </div>
                  </Card>

                  {/* Active Download Progress Banner */}
                  {dlProgress && (
                    <Card className={styles.card}>
                      <div className={styles.sliderRow}>
                        <Text weight="semibold" size={300}>
                          Downloading Cross Series pack ({dlProgress.done}/{dlProgress.total}): {dlProgress.file}
                        </Text>
                        <Badge appearance="tint" color="brand">
                          {Math.round((dlProgress.done / Math.max(1, dlProgress.total)) * 100)}%
                        </Badge>
                      </div>
                      <ProgressBar value={dlProgress.done / Math.max(1, dlProgress.total)} />
                    </Card>
                  )}

                  {/* Official Cross Series Catalog Filters */}
                  <Card className={styles.card}>
                    <div className={styles.filterBar}>
                      <Input
                        contentBefore={<Search20Regular />}
                        placeholder="Search Crossquare, CrossPixel, StarCross, Invert..."
                        aria-label="Search Cross Series cursor packs"
                        value={skinSearch}
                        onChange={(_, d) => setSkinSearch(d.value)}
                        style={{ flex: 1, minWidth: 220 }}
                      />
                      <Dropdown
                        aria-label="Filter by cursor family"
                        value={`Family: ${familyFilter}`}
                        selectedOptions={[familyFilter]}
                        onOptionSelect={(_, d) => setFamilyFilter(d.optionValue ?? 'All')}
                        style={{ minWidth: 210 }}
                      >
                        {familyOptions.map((f) => (
                          <Option key={f} value={f}>
                            {f}
                          </Option>
                        ))}
                      </Dropdown>
                    </div>

                    <TabList
                      size="small"
                      selectedValue={seriesFilter}
                      onTabSelect={(_, d) => setSeriesFilter(String(d.value))}
                    >
                      {SERIES_FILTERS.map((s) => (
                        <Tab key={s} value={s}>
                          {s === 'All' ? `All Series (${catalog.length})` : s}
                        </Tab>
                      ))}
                    </TabList>

                    <div className={styles.catalogGrid}>
                      {filteredCatalog.map((item) => {
                        const isActive = state.active_scheme.toLowerCase() === item.name.toLowerCase();
                        const isDownloading = busyPackId === item.id;
                        return (
                          <Card key={item.id} className={mergeClasses(styles.skinCard, 'wch-hover-lift')}>
                            <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
                              <div className={styles.cardHeaderRow}>
                                <Text weight="semibold" size={300}>
                                  {item.name}
                                </Text>
                                {isActive && (
                                  <Badge appearance="filled" color="success" size="small">
                                    Active
                                  </Badge>
                                )}
                              </div>

                              <div className={styles.skinBadges}>
                                <Badge appearance="tint" color="brand" size="small">
                                  {item.family}
                                </Badge>
                                <Badge appearance="outline" color="informative" size="small">
                                  {item.colorway}
                                </Badge>
                                {item.series !== 'Standard' && (
                                  <Badge appearance="tint" color="warning" size="small">
                                    {item.series}
                                  </Badge>
                                )}
                              </div>

                              <Text size={200} style={{ color: tokens.colorNeutralForeground2 }}>
                                {item.description}
                              </Text>
                              <Text size={100} className="wch-mono" style={{ color: tokens.colorNeutralForeground3 }}>
                                {item.repo} · {item.format_tag}
                              </Text>
                            </div>

                            <Button
                              size="small"
                              appearance={isActive ? 'secondary' : 'primary'}
                              icon={isDownloading ? <Spinner size="tiny" /> : <CloudArrowDown20Regular />}
                              disabled={busyPackId !== null}
                              onClick={() => handleInstallCrossPack(item)}
                            >
                              {isDownloading ? 'Installing...' : isActive ? 'Re-install & Apply' : 'Download & Apply'}
                            </Button>
                          </Card>
                        );
                      })}
                    </div>
                  </Card>
                </div>
              )}

              {/* ==================== PAGE 5: .CUR / .ANI FPS LAB ==================== */}
              {page === 'lab' && (
                <div key="lab" className={mergeClasses(styles.pageStack, 'wch-page-enter')}>
                  <div className={styles.pageHeader}>
                    <Title2 as="h1">.cur / .ani Binary Inspector &amp; FPS Patcher</Title2>
                    <Text size={300} style={{ color: tokens.colorNeutralForeground2 }}>
                      Decode embedded DPI bitmaps, hotspots, 1bpp XOR vs 32-bit RGBA PNG/DIB formats, and patch any .ani JifRate up to 60 FPS.
                    </Text>
                  </div>

                  <Card className={styles.card}>
                    <div style={{ display: 'grid', gridTemplateColumns: '172px 1fr', gap: 18, alignItems: 'start' }}>
                      <div className={styles.previewBox}>
                        <img
                          src={
                            labPath
                              ? `/preview/file?path=${encodeURIComponent(labPath)}&step=${
                                  animPaused ? 0 : animTick % Math.max(1, labInfo?.frame_count ?? 1)
                                }&size=136&rev=${previewRev}`
                              : `/preview/slot?idx=3&step=${busyStep}&size=136&rev=${previewRev}`
                          }
                          alt="Live inspected cursor preview"
                          style={{ width: 136, height: 136, borderRadius: 8, display: 'block' }}
                        />
                        <Badge appearance="tint" color="brand" size="small">
                          {labInfo
                            ? labInfo.is_ani
                              ? `.ANI · ${labInfo.frame_count}f @ ${labInfo.fps.toFixed(1)} FPS`
                              : `.CUR · ${labInfo.entries.length} DPI sizes`
                            : 'No file loaded'}
                        </Badge>
                      </div>

                      <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
                        <div className={styles.presetRow}>
                          <Button
                            appearance="primary"
                            onClick={async () => {
                              try {
                                const r = await invoke<{ cancelled?: boolean; path?: string; info?: CursorInspection }>(
                                  'lab_pick_file',
                                );
                                if (!r.cancelled && r.path && r.info) {
                                  setLabPath(r.path);
                                  setLabInfo(r.info);
                                  if (r.info.is_ani) setPatchJif(Math.min(10, Math.max(1, r.info.jif_rate)));
                                }
                              } catch (e) {
                                notify((e as Error).message, 'error');
                              }
                            }}
                          >
                            Open .cur / .ani File...
                          </Button>
                          <Button
                            onClick={async () => {
                              try {
                                const r = await invoke<{ path: string; info: CursorInspection }>('lab_load_active_slot', { index: 3 });
                                setLabPath(r.path);
                                setLabInfo(r.info);
                                if (r.info.is_ani) setPatchJif(Math.min(10, Math.max(1, r.info.jif_rate)));
                                notify('Loaded active Busy cursor into Lab', 'info');
                              } catch (e) {
                                notify((e as Error).message, 'error');
                              }
                            }}
                          >
                            Inspect Active Busy
                          </Button>
                          <Button
                            onClick={async () => {
                              try {
                                const r = await invoke<{ path: string; info: CursorInspection }>('lab_load_active_slot', { index: 2 });
                                setLabPath(r.path);
                                setLabInfo(r.info);
                                if (r.info.is_ani) setPatchJif(Math.min(10, Math.max(1, r.info.jif_rate)));
                                notify('Loaded active Working cursor into Lab', 'info');
                              } catch (e) {
                                notify((e as Error).message, 'error');
                              }
                            }}
                          >
                            Inspect Active Working
                          </Button>
                        </div>

                        <div className={mergeClasses(styles.monoBox, 'wch-mono wch-selectable')}>
                          {labInfo
                            ? [
                                `File   : ${labInfo.file_name} (${(labInfo.file_size / 1024).toFixed(1)} KB)`,
                                labInfo.is_ani
                                  ? `Timing : ${labInfo.frame_count} frames / ${labInfo.step_count} steps · JifRate=${labInfo.jif_rate} (${labInfo.fps.toFixed(1)} FPS · ${labInfo.cycle_ms.toFixed(0)} ms/loop)`
                                  : null,
                                labInfo.title ? `Title  : ${labInfo.title}` : null,
                                labInfo.author ? `Author : ${labInfo.author}` : null,
                                'Embedded DPI Images:',
                                ...labInfo.entries.map(
                                  (e) =>
                                    `  • ${String(e.width).padStart(3)}×${String(e.height).padEnd(3)} px  hot=(${e.hot_x},${e.hot_y})  ${e.format_desc}  (${(e.bytes / 1024).toFixed(1)} KB)`,
                                ),
                              ]
                                .filter(Boolean)
                                .join('\n')
                            : 'Pick any .cur or .ani file to inspect embedded DPI sizes, hotspots, format, and JifRate.'}
                        </div>

                        <Card className={styles.card}>
                          <div className={styles.sliderRow}>
                            <Text weight="semibold" size={300}>
                              .ani JifRate / FPS Speed Patcher
                            </Text>
                            <Badge appearance="tint" color="brand">
                              JifRate = {patchJif} ({(60 / patchJif).toFixed(1)} FPS
                              {patchJif === 1 ? ' — Native Max' : patchJif === 3 ? ' — Aero Speed' : ''})
                            </Badge>
                          </div>
                          <Slider
                            min={1}
                            max={10}
                            step={1}
                            value={patchJif}
                            aria-label="Target ANI JifRate speed"
                            onChange={(_, d) => setPatchJif(Math.round(d.value))}
                          />
                          <div>
                            <Button
                              appearance="primary"
                              disabled={!labInfo?.is_ani}
                              onClick={async () => {
                                try {
                                  const r = await invoke<{ cancelled?: boolean; path?: string; info?: CursorInspection }>(
                                    'lab_patch_save',
                                    { jifRate: patchJif },
                                  );
                                  if (!r.cancelled && r.path && r.info) {
                                    setLabPath(r.path);
                                    setLabInfo(r.info);
                                    notify(`Saved patched .ani (JifRate=${patchJif}, ${(60 / patchJif).toFixed(0)} FPS)!`);
                                  }
                                } catch (e) {
                                  notify((e as Error).message, 'error');
                                }
                              }}
                            >
                              Save Speed-Patched .ani Copy...
                            </Button>
                          </div>
                        </Card>
                      </div>
                    </div>
                  </Card>
                </div>
              )}

              {/* ==================== PAGE 6: BUILT-IN CHRD (144Hz+ DWM VSYNC) ==================== */}
              {page === 'chrd' && (
                <div key="chrd" className={mergeClasses(styles.pageStack, 'wch-page-enter')}>
                  <div className={styles.pageHeader}>
                    <div style={{ display: 'flex', alignItems: 'center', gap: 10, flexWrap: 'wrap' }}>
                      <Title2 as="h1">CHRD — 144Hz+ DWM VSync Engine</Title2>
                      <Badge
                        appearance={chrdSnap?.running ? 'filled' : 'tint'}
                        color={chrdSnap?.running ? 'success' : 'brand'}
                        size="medium"
                      >
                        {chrdSnap?.running
                          ? `Active · ${chrdSnap.effective_hz.toFixed(0)} Hz VSync`
                          : `Idle · ${(chrdReport?.monitor_hz ?? chrdSnap?.monitor_hz ?? 144).toFixed(0)} Hz Ready`}
                      </Badge>
                    </div>
                    <Text size={300} style={{ color: tokens.colorNeutralForeground2 }}>
                      Built-in Cursor High-Refresh Daemon bypassing Windows&apos; 60 FPS .ani limit via pre-baked 1bpp hardware XOR frames synced to DwmFlush().
                    </Text>
                  </div>

                  <Card className={styles.card}>
                    <div className={styles.cardHeaderRow}>
                      <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
                        <Title3 as="h2" block style={{ fontSize: 16 }}>
                          {chrdSnap?.running
                            ? `CHRD Active: ${chrdSnap.effective_hz.toFixed(1)} Hz VSync · ${chrdSnap.total_handles} handles · ${chrdSnap.frames_pushed} frames pushed`
                            : `Monitor DWM VSync: ${(chrdReport?.monitor_hz ?? 144).toFixed(1)} Hz (${(
                                1000 / Math.max(1, chrdReport?.monitor_hz ?? 144)
                              ).toFixed(2)} ms/frame) · ${chrdReport?.cursor_size ?? 32}×${chrdReport?.cursor_size ?? 32} px`}
                        </Title3>
                        <Text size={200} block style={{ color: tokens.colorNeutralForeground2 }}>
                          Smart Daemon makes 0 cursor updates during normal pointer movement and auto-restores via SPI_SETCURSORS on Stop or exit.
                        </Text>
                      </div>
                      <div style={{ display: 'flex', gap: 8 }}>
                        <Button
                          appearance="primary"
                          icon={<Flash20Regular />}
                          onClick={async () => {
                            try {
                              const r = await invoke<{ snapshot: ChrdSnapshot }>('chrd_toggle');
                              setChrdSnap(r.snapshot);
                              notify(
                                r.snapshot.running
                                  ? `CHRD started at ${r.snapshot.effective_hz.toFixed(0)} Hz DWM VSync!`
                                  : 'CHRD stopped & Windows cursors restored',
                              );
                            } catch (e) {
                              notify((e as Error).message, 'error');
                            }
                          }}
                        >
                          {chrdSnap?.running ? 'Stop & Restore Cursors' : 'Start CHRD Engine'}
                        </Button>
                        <Button
                          onClick={async () => {
                            try {
                              const r = await invoke<{ report: ChrdSelfTestReport; text: string; ok: boolean }>(
                                'chrd_self_test',
                              );
                              setChrdReport(r.report);
                              setChrdReportText(r.text);
                              notify(
                                `CHRD Self-Test ${r.ok ? 'PASSED' : 'FAILED'}: ${r.report.verified_handles}/${r.report.total_handles} 1bpp XOR OK`,
                                r.ok ? 'success' : 'error',
                              );
                            } catch (e) {
                              notify((e as Error).message, 'error');
                            }
                          }}
                        >
                          Run Self-Test
                        </Button>
                      </div>
                    </div>
                  </Card>

                  <Card className={styles.card}>
                    <div style={{ display: 'grid', gridTemplateColumns: '1fr 196px', gap: 20, alignItems: 'center' }}>
                      <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
                        <Text weight="semibold" size={400}>
                          Live Engine Configuration (Hot-Swappable While Running)
                        </Text>

                        <div className={styles.formRow}>
                          <Label htmlFor="chrd-mode">Mode:</Label>
                          <Dropdown
                            id="chrd-mode"
                            value={CHRD_MODES[chrdModeIdx]}
                            selectedOptions={[String(chrdModeIdx)]}
                            onOptionSelect={(_, d) =>
                              pushChrdConfig(Number(d.optionValue ?? 0), chrdSpeedIdx, chrdSizeIdx, chrdOutline)
                            }
                          >
                            {CHRD_MODES.map((m, i) => (
                              <Option key={m} value={String(i)}>
                                {m}
                              </Option>
                            ))}
                          </Dropdown>
                        </div>

                        <div className={styles.formRow}>
                          <Label htmlFor="chrd-speed">Speed Tier:</Label>
                          <Dropdown
                            id="chrd-speed"
                            value={CHRD_SPEEDS[chrdSpeedIdx]}
                            selectedOptions={[String(chrdSpeedIdx)]}
                            onOptionSelect={(_, d) =>
                              pushChrdConfig(chrdModeIdx, Number(d.optionValue ?? 0), chrdSizeIdx, chrdOutline)
                            }
                          >
                            {CHRD_SPEEDS.map((s, i) => (
                              <Option key={s} value={String(i)}>
                                {s}
                              </Option>
                            ))}
                          </Dropdown>
                        </div>

                        <div className={styles.formRow}>
                          <Label htmlFor="chrd-size">Cursor Size:</Label>
                          <Dropdown
                            id="chrd-size"
                            value={CHRD_SIZES[chrdSizeIdx].label}
                            selectedOptions={[String(chrdSizeIdx)]}
                            onOptionSelect={(_, d) =>
                              pushChrdConfig(chrdModeIdx, chrdSpeedIdx, Number(d.optionValue ?? 0), chrdOutline)
                            }
                          >
                            {CHRD_SIZES.map((sz, i) => (
                              <Option key={sz.label} value={String(i)}>
                                {sz.label}
                              </Option>
                            ))}
                          </Dropdown>
                        </div>

                        <Checkbox
                          checked={chrdOutline}
                          label="Outlined XOR Style (add 1px crisp black border for mid-gray legibility)"
                          onChange={(_, d) => pushChrdConfig(chrdModeIdx, chrdSpeedIdx, chrdSizeIdx, Boolean(d.checked))}
                        />
                      </div>

                      <div className={styles.previewBox}>
                        <Text size={100} weight="semibold" style={{ letterSpacing: '0.06em', opacity: 0.78 }}>
                          HARDWARE XOR PREVIEW
                        </Text>
                        <img
                          src={`/preview/chrd?role=${chrdRoleName}&phase=${chrdPhase}&outline=${chrdOutline ? 1 : 0}&size=148`}
                          alt="Live CHRD hardware XOR split preview"
                          style={{ width: 148, height: 148, borderRadius: 8, display: 'block' }}
                        />
                        <Text size={100} style={{ color: tokens.colorNeutralForeground2 }}>
                          Dark | Light XOR Split
                        </Text>
                      </div>
                    </div>
                  </Card>

                  <Card className={styles.card}>
                    <Text weight="semibold" size={400}>
                      CHRD Diagnostics &amp; Self-Test Output
                    </Text>
                    <div className={mergeClasses(styles.monoBox, 'wch-mono wch-selectable')}>{chrdReportText}</div>
                  </Card>
                </div>
              )}
            </main>
          </div>
        </div>
      </div>

      {/* Multi-Pack ZIP Selection Dialog */}
      <Dialog open={zipDialog !== null} onOpenChange={(_, d) => !d.open && setZipDialog(null)}>
        <DialogSurface>
          <DialogBody>
            <DialogTitle>Choose Cursor Pack Inside .zip Archive</DialogTitle>
            <DialogContent>
              <div style={{ display: 'flex', flexDirection: 'column', gap: 8, maxHeight: 340, overflowY: 'auto' }}>
                {zipDialog?.packs.map((p) => (
                  <Card key={p.subdir} style={{ padding: '10px 12px' }}>
                    <div className={styles.cardHeaderRow}>
                      <div>
                        <Text weight="semibold" block>
                          {p.display_name}
                        </Text>
                        <Text size={200} className="wch-mono" style={{ color: tokens.colorNeutralForeground2 }}>
                          {p.subdir || '(archive root)'} · {p.cursor_count} cursor files
                        </Text>
                      </div>
                      <Button
                        size="small"
                        appearance="primary"
                        disabled={busyPackId !== null}
                        onClick={() => zipDialog && handleInstallZipSubdir(zipDialog.zipPath, p.subdir)}
                      >
                        Install &amp; Apply
                      </Button>
                    </div>
                  </Card>
                ))}
              </div>
            </DialogContent>
            <DialogActions>
              <Button appearance="secondary" onClick={() => setZipDialog(null)}>
                Cancel
              </Button>
            </DialogActions>
          </DialogBody>
        </DialogSurface>
      </Dialog>
    </FluentProvider>
  );
};
