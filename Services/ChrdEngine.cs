using System.Diagnostics;
using System.Runtime.InteropServices;
using Avalonia.Media.Imaging;
using Microsoft.Win32;

namespace Wch.Services;

public enum ChrdRole { Working, Busy, Link, Help }
public enum ChrdSpeedTier { NativeVSync = 0, Cap60 = 1, Cap20 = 2 }

public sealed record ChrdConfig(int ModeIndex, ChrdSpeedTier Speed, int SizePx, bool Outline);

public sealed record ChrdSelfTestReport(
    double MonitorHz,
    int CursorSize,
    bool Outline,
    int WorkingFrames,
    int BusyFrames,
    int LinkFrames,
    int HelpFrames,
    int VerifiedHandles,
    int TotalHandles,
    double BuildMs)
{
    public bool Ok => VerifiedHandles == TotalHandles && TotalHandles > 0;
    public string FormatSummary() =>
        $"CHRD Self-Test — {(Ok ? "PASSED" : "FAILED")}\n" +
        $"DWM VSync : {MonitorHz:F1} Hz ({1000.0 / Math.Max(1.0, MonitorHz):F2} ms/VBlank)\n" +
        $"Size      : {CursorSize}×{CursorSize} px ({(Outline ? "Outlined XOR" : "Pure Hardware XOR")})\n" +
        $"Pre-baked : working={WorkingFrames}, busy={BusyFrames}, link={LinkFrames}, help={HelpFrames} ({BuildMs:F1} ms)\n" +
        $"1bpp XOR  : {VerifiedHandles}/{TotalHandles} verified via GetIconInfo";
}

public sealed record ChrdSnapshot(bool Running, double MonitorHz, double EffectiveHz, int ActualSize, int TotalHandles, long FramesPushed);

public sealed class ChrdEngine : IDisposable
{
    private const byte TRANS = 0, INVERT = 1, BLACK = 2, WHITE = 3;
    private const uint OCR_NORMAL = 32512, OCR_WAIT = 32514, OCR_HAND = 32649, OCR_APPSTARTING = 32650, OCR_HELP = 32651;
    private const uint SPI_SETCURSORS = 0x0057, CURSOR_SHOWING = 1;
    private const int SM_CXCURSOR = 13;

    [StructLayout(LayoutKind.Sequential)] private struct POINT { public int X, Y; }
    [StructLayout(LayoutKind.Sequential)] private struct CURSORINFO { public uint cbSize, flags; public IntPtr hCursor; public POINT pt; }
    [StructLayout(LayoutKind.Sequential)] private struct ICONINFO { public int fIcon; public uint xHot, yHot; public IntPtr hbmMask, hbmColor; }

    [DllImport("user32.dll")] private static extern IntPtr CreateCursor(IntPtr hInst, int xHot, int yHot, int w, int h, byte[] andPlane, byte[] xorPlane);
    [DllImport("user32.dll")] private static extern IntPtr CopyIcon(IntPtr hIcon);
    [DllImport("user32.dll")] private static extern bool DestroyCursor(IntPtr hCur);
    [DllImport("user32.dll")] private static extern bool SetSystemCursor(IntPtr hCur, uint id);
    [DllImport("user32.dll")] private static extern IntPtr LoadCursorW(IntPtr hInst, IntPtr name);
    [DllImport("user32.dll")] private static extern bool GetCursorInfo(ref CURSORINFO ci);
    [DllImport("user32.dll")] private static extern bool GetIconInfo(IntPtr hIcon, out ICONINFO info);
    [DllImport("user32.dll")] private static extern bool SystemParametersInfoW(uint act, uint p1, IntPtr p2, uint f);
    [DllImport("user32.dll")] private static extern int GetSystemMetrics(int idx);
    [DllImport("user32.dll")] private static extern uint GetDpiForSystem();
    [DllImport("gdi32.dll")] private static extern bool DeleteObject(IntPtr obj);
    [DllImport("dwmapi.dll")] private static extern int DwmFlush();

    private sealed class Canvas
    {
        public readonly int Size;
        public readonly double Scale, Cx, Cy;
        public readonly byte[] Grid;
        public int HotX, HotY;

        public Canvas(int size, bool odd)
        {
            Size = size;
            Scale = size / 32.0;
            int strokePx = (int)Math.Round((odd ? 1.0 : 2.0) * Scale);
            Cx = Cy = (strokePx % 2 == 0) ? size / 2.0 - 0.5 : size / 2.0 - 1.0;
            HotX = (int)Math.Floor(Cx + 0.01);
            HotY = (int)Math.Floor(Cy + 0.01);
            Grid = new byte[size * size];
        }

        public double Snap(double v) => Math.Round(v * Scale) / Scale;

        public void SetHotLogical(double lx, double ly)
        {
            HotX = Math.Clamp((int)Math.Round(Cx + lx * Scale), 0, Size - 1);
            HotY = Math.Clamp((int)Math.Round(Cy + ly * Scale), 0, Size - 1);
        }

        public void Fill(Func<double, double, bool> pred, byte val)
        {
            for (int py = 0; py < Size; py++)
            {
                double ly = (py - Cy) / Scale;
                int row = py * Size;
                for (int px = 0; px < Size; px++)
                    if (pred((px - Cx) / Scale, ly)) Grid[row + px] = val;
            }
        }

        public void Rect(double x0, double y0, double x1, double y1, byte val)
        {
            double loX = Math.Min(x0, x1), hiX = Math.Max(x0, x1);
            double loY = Math.Min(y0, y1), hiY = Math.Max(y0, y1);
            double mx = 0.5 * (loX + hiX), my = 0.5 * (loY + hiY);
            double hx = 0.5 * (hiX - loX) - 1e-6, hy = 0.5 * (hiY - loY) - 1e-6;
            Fill((x, y) => Math.Abs(x - mx) < hx && Math.Abs(y - my) < hy, val);
        }

        public void Cross(double cx, double cy, double arm, double thick, byte val)
        {
            double hw = thick * 0.5;
            Rect(cx - arm, cy - hw, cx + arm, cy + hw, val);
            Rect(cx - hw, cy - arm, cx + hw, cy + arm, val);
        }

        public void RotCross(double cx, double cy, double arm, double thick, double ang, byte val)
        {
            double ca = Math.Cos(ang), sa = Math.Sin(ang), hw = thick * 0.5 - 1e-6, lim = arm - 1e-6;
            Fill((x, y) =>
            {
                double rx = x - cx, ry = y - cy;
                double u = Math.Abs(rx * ca + ry * sa), v = Math.Abs(-rx * sa + ry * ca);
                return (u <= lim && v < hw) || (v <= lim && u < hw);
            }, val);
        }

        public void RingArc(double cx, double cy, double r, double thick, double startDeg, double sweepDeg, byte val)
        {
            double rIn = r - thick * 0.5, rOut = r + thick * 0.5;
            double start = ((startDeg % 360) + 360) % 360;
            Fill((x, y) =>
            {
                double dx = x - cx, dy = y - cy;
                double d = Math.Sqrt(dx * dx + dy * dy);
                if (d < rIn || d > rOut) return false;
                if (sweepDeg >= 360) return true;
                double a = (Math.Atan2(dx, -dy) * 180.0 / Math.PI % 360 + 360) % 360;
                double rel = ((a - start) % 360 + 360) % 360;
                return rel <= sweepDeg;
            }, val);
        }

        public void Brackets(double dist, double leg, double thick, byte val)
        {
            foreach (double sx in new[] { -1.0, 1.0 })
            foreach (double sy in new[] { -1.0, 1.0 })
            {
                double xo = sx * dist, xi = sx * (dist - leg), yo = sy * dist, yi = sy * (dist - leg);
                Rect(xo, yo, xi, yo - sy * thick, val);
                Rect(xo, yo, xo - sx * thick, yi, val);
            }
        }

        public void ApplyOutline()
        {
            int rad = Math.Max(1, (int)Math.Round(Scale));
            double r2 = rad * rad + 0.5;
            var src = (byte[])Grid.Clone();
            for (int y = 0; y < Size; y++)
            for (int x = 0; x < Size; x++)
            {
                int idx = y * Size + x;
                if (src[idx] != TRANS) continue;
                bool hit = false;
                for (int dy = -rad; dy <= rad && !hit; dy++)
                {
                    int ny = y + dy;
                    if (ny < 0 || ny >= Size) continue;
                    for (int dx = -rad; dx <= rad; dx++)
                    {
                        if (dx * dx + dy * dy <= r2)
                        {
                            int nx = x + dx;
                            if (nx >= 0 && nx < Size && src[ny * Size + nx] == INVERT) { hit = true; break; }
                        }
                    }
                }
                if (hit) Grid[idx] = BLACK;
            }
        }

        public IntPtr ToHCursor()
        {
            int rb = ((Size + 15) / 16) * 2;
            var andP = new byte[rb * Size];
            var xorP = new byte[rb * Size];
            for (int y = 0; y < Size; y++)
            {
                int gr = y * Size, pr = y * rb;
                for (int x = 0; x < Size; x++)
                {
                    int bi = pr + (x >> 3);
                    byte bit = (byte)(1 << (7 - (x & 7)));
                    switch (Grid[gr + x])
                    {
                        case TRANS: andP[bi] |= bit; break;
                        case INVERT: andP[bi] |= bit; xorP[bi] |= bit; break;
                        case BLACK: break;
                        case WHITE: xorP[bi] |= bit; break;
                        default: andP[bi] |= bit; break;
                    }
                }
            }
            return CreateCursor(IntPtr.Zero, HotX, HotY, Size, Size, andP, xorP);
        }
    }

    private sealed class FrameBank : IDisposable
    {
        public readonly IntPtr[] Working, Busy, Link, Help;
        public readonly IntPtr Normal;
        public int TotalHandles => Working.Length + Busy.Length + Link.Length + Help.Length + 1;

        public FrameBank(int size, int fps, bool outline)
        {
            int nf = Math.Clamp((int)Math.Round(fps * 0.85), 24, 360);
            int nh = Math.Clamp(fps, 24, 360);
            Working = Build(ChrdRole.Working, size, nf, outline);
            Busy = Build(ChrdRole.Busy, size, nf, outline);
            Link = Build(ChrdRole.Link, size, nf, outline);
            Help = Build(ChrdRole.Help, size, nh, outline);
            var nc = new Canvas(size, outline);
            nc.Cross(0, 0, 9.0, outline ? 1.0 : 2.0, INVERT);
            if (outline) nc.ApplyOutline();
            Normal = nc.ToHCursor();
        }

        private static IntPtr[] Build(ChrdRole role, int size, int count, bool outline)
        {
            var arr = new IntPtr[count];
            for (int i = 0; i < count; i++)
                arr[i] = RenderCanvas(role, size, (double)i / count, outline).ToHCursor();
            return arr;
        }

        public IntPtr[] ForRole(ChrdRole r) => r switch
        {
            ChrdRole.Working => Working, ChrdRole.Busy => Busy, ChrdRole.Link => Link, _ => Help
        };

        public IEnumerable<IntPtr> All() => Working.Concat(Busy).Concat(Link).Concat(Help).Append(Normal);

        public void Dispose()
        {
            foreach (var h in All()) if (h != IntPtr.Zero) DestroyCursor(h);
        }
    }

    private static Canvas RenderCanvas(ChrdRole role, int size, double t, bool outline)
    {
        var c = new Canvas(size, false);
        switch (role)
        {
            case ChrdRole.Working:
                c.Cross(0, 0, 6.0, outline ? 1.2 : 2.0, INVERT);
                c.RingArc(0, 0, 11.0, outline ? 1.4 : 2.15, t * 360.0, 120.0 + 30.0 * Math.Sin(2 * Math.PI * t), INVERT);
                break;
            case ChrdRole.Busy:
                double se = 0.5 * (1.0 - Math.Cos(Math.PI * t));
                double u = 0.25 * t + 0.75 * se;
                double ang = u * (Math.PI / 2.0);
                c.RotCross(0, 0, 7.8 - 0.6 * Math.Sin(2 * ang), (outline ? 1.3 : 2.05) + 0.22 * Math.Sin(2 * ang), ang, INVERT);
                double dr = outline ? 0.75 : 1.0;
                foreach (double sx in new[] { -1.0, 1.0 })
                foreach (double sy in new[] { -1.0, 1.0 })
                    c.Rect(sx * 10.5 - dr, sy * 10.5 - dr, sx * 10.5 + dr, sy * 10.5 + dr, INVERT);
                break;
            case ChrdRole.Link:
                c.Cross(0, 0, 6.0, outline ? 1.2 : 2.0, INVERT);
                double br = 0.5 * (1.0 - Math.Cos(2 * Math.PI * t));
                c.Brackets(c.Snap(11.4 - 2.4 * br), 3.8, Math.Max(1.0 / c.Scale, c.Snap(outline ? 1.2 : 2.0)), INVERT);
                break;
            case ChrdRole.Help:
                c.Cross(-4, -4, 6.5, outline ? 1.2 : 2.0, INVERT);
                c.SetHotLogical(-4, -4);
                double by = 6.8 + c.Snap(-1.2 * Math.Sin(2 * Math.PI * t));
                double bx = 6.8;
                if (outline)
                {
                    c.Rect(bx - 2.4, by - 5.0, bx + 2.4, by - 3.8, INVERT);
                    c.Rect(bx - 2.8, by - 4.4, bx - 1.6, by - 2.6, INVERT);
                    c.Rect(bx + 1.6, by - 4.4, bx + 2.8, by - 1.0, INVERT);
                    c.Rect(bx - 0.6, by - 1.6, bx + 2.2, by - 0.4, INVERT);
                    c.Rect(bx - 0.6, by - 1.2, bx + 0.6, by + 1.4, INVERT);
                    c.Rect(bx - 0.7, by + 3.0, bx + 0.7, by + 4.4, INVERT);
                }
                else
                {
                    c.Rect(bx - 2.6, by - 5.2, bx + 2.6, by - 3.6, INVERT);
                    c.Rect(bx - 3.2, by - 4.4, bx - 1.6, by - 2.4, INVERT);
                    c.Rect(bx + 1.6, by - 4.4, bx + 3.2, by - 0.8, INVERT);
                    c.Rect(bx - 0.8, by - 1.6, bx + 2.4, by + 0.0, INVERT);
                    c.Rect(bx - 0.8, by - 1.2, bx + 0.8, by + 1.6, INVERT);
                    c.Rect(bx - 0.9, by + 3.0, bx + 0.9, by + 4.8, INVERT);
                }
                break;
        }
        if (outline) c.ApplyOutline();
        return c;
    }

    public static int DetectCursorSize()
    {
        double dpi = Math.Max(96u, GetDpiForSystem());
        double baseSz = 32;
        using (var k = Registry.CurrentUser.OpenSubKey(@"Control Panel\Cursors"))
            if (k?.GetValue("CursorBaseSize") is int sz && sz is >= 16 and <= 256) baseSz = sz;
        double sm = Math.Max(32, GetSystemMetrics(SM_CXCURSOR));
        double phys = Math.Max(baseSz * (dpi / 96.0), sm);
        return Math.Clamp((int)Math.Round(phys / 16.0) * 16, 32, 128);
    }

    public static double MeasureDwmHz()
    {
        if (DwmFlush() != 0) return 60.0;
        const int samples = 12;
        var sw = Stopwatch.StartNew();
        for (int i = 0; i < samples; i++)
            if (DwmFlush() != 0) return 60.0;
        sw.Stop();
        return sw.Elapsed.TotalSeconds > 0 ? Math.Clamp(samples / sw.Elapsed.TotalSeconds, 30.0, 500.0) : 60.0;
    }

    public static ChrdSelfTestReport RunSelfTest(ChrdConfig cfg)
    {
        double hz = MeasureDwmHz();
        int fps = Math.Clamp((int)Math.Round(hz), 20, 360);
        int size = cfg.SizePx == 0 ? DetectCursorSize() : Math.Clamp(cfg.SizePx, 32, 128);
        var sw = Stopwatch.StartNew();
        using var bank = new FrameBank(size, fps, cfg.Outline);
        sw.Stop();

        int verified = 0;
        foreach (var h in bank.All())
        {
            if (h == IntPtr.Zero) continue;
            if (GetIconInfo(h, out var info))
            {
                if (info.fIcon == 0 && info.hbmColor == IntPtr.Zero && info.hbmMask != IntPtr.Zero) verified++;
                if (info.hbmMask != IntPtr.Zero) DeleteObject(info.hbmMask);
                if (info.hbmColor != IntPtr.Zero) DeleteObject(info.hbmColor);
            }
        }
        return new ChrdSelfTestReport(hz, size, cfg.Outline, bank.Working.Length, bank.Busy.Length, bank.Link.Length, bank.Help.Length, verified, bank.TotalHandles, sw.Elapsed.TotalMilliseconds);
    }

    public static unsafe void RenderPreviewToBitmap(WriteableBitmap wb, ChrdRole role, double phase, bool outline)
    {
        int size = wb.PixelSize.Width;
        var c = RenderCanvas(role, size, phase - Math.Floor(phase), outline);
        int half = size / 2;
        using var fb = wb.Lock();
        byte* dst = (byte*)fb.Address;
        for (int y = 0; y < size; y++)
        for (int x = 0; x < size; x++)
        {
            byte b, g, r;
            if (x == half) { b = 110; g = 104; r = 98; }
            else if (x < half) { b = 22; g = 17; r = 15; }
            else { b = 248; g = 245; r = 242; }

            switch (c.Grid[y * size + x])
            {
                case INVERT: b = (byte)(255 - b); g = (byte)(255 - g); r = (byte)(255 - r); break;
                case BLACK: b = 12; g = 12; r = 16; break;
                case WHITE: b = 250; g = 250; r = 252; break;
            }
            int o = (y * size + x) * 4;
            dst[o] = b; dst[o + 1] = g; dst[o + 2] = r; dst[o + 3] = 255;
        }
    }

    private volatile bool _running;
    private volatile ChrdConfig _cfg = new(0, ChrdSpeedTier.NativeVSync, 0, false);
    private double _monitorHz = 60.0;
    private int _actualSize = 32;
    private int _totalHandles;
    private long _framesPushed;
    private Thread? _worker;

    public ChrdEngine(double initialHz)
    {
        _monitorHz = initialHz;
        _actualSize = DetectCursorSize();
    }

    public bool IsRunning => _running;
    public void UpdateConfig(ChrdConfig cfg) => _cfg = cfg;

    public ChrdSnapshot GetSnapshot()
    {
        var c = _cfg;
        double eff = c.Speed switch
        {
            ChrdSpeedTier.Cap60 => Math.Min(60.0, _monitorHz),
            ChrdSpeedTier.Cap20 => Math.Min(20.0, _monitorHz),
            _ => _monitorHz
        };
        return new ChrdSnapshot(_running, _monitorHz, eff, _actualSize, _totalHandles, Interlocked.Read(ref _framesPushed));
    }

    public void Start(ChrdConfig cfg)
    {
        _cfg = cfg;
        if (_running) return;
        _running = true;
        Interlocked.Exchange(ref _framesPushed, 0);
        _worker = new Thread(WorkerLoop) { IsBackground = true, Name = "WCH-CHRD-VSync" };
        _worker.Start();
    }

    public void Stop()
    {
        _running = false;
        _worker?.Join(1200);
        _worker = null;
    }

    private static void ApplyFrame(IntPtr tmpl, uint ocrId)
    {
        if (tmpl == IntPtr.Zero) return;
        var clone = CopyIcon(tmpl);
        if (clone != IntPtr.Zero && !SetSystemCursor(clone, ocrId)) DestroyCursor(clone);
    }

    private void WorkerLoop()
    {
        try
        {
            double hz = MeasureDwmHz();
            _monitorHz = hz;
            int bankFps = Math.Clamp((int)Math.Round(hz), 20, 360);
            var cfg = _cfg;
            int curSz = cfg.SizePx == 0 ? DetectCursorSize() : Math.Clamp(cfg.SizePx, 32, 128);
            bool curOut = cfg.Outline;
            int curMode = cfg.ModeIndex;

            var bank = new FrameBank(curSz, bankFps, curOut);
            _actualSize = curSz;
            _totalHandles = bank.TotalHandles;

            var startSw = Stopwatch.StartNew();
            var stepSw = Stopwatch.StartNew();
            int[] lastIdx = [-1, -1, -1, -1];
            int lastPrev = -1;
            (ChrdRole Role, uint Ocr, double Cycle)[] roles =
            [
                (ChrdRole.Working, OCR_APPSTARTING, 0.85),
                (ChrdRole.Busy, OCR_WAIT, 0.85),
                (ChrdRole.Link, OCR_HAND, 0.85),
                (ChrdRole.Help, OCR_HELP, 1.0),
            ];

            try
            {
                while (_running)
                {
                    cfg = _cfg;
                    int wantSz = cfg.SizePx == 0 ? DetectCursorSize() : Math.Clamp(cfg.SizePx, 32, 128);
                    if (wantSz != curSz || cfg.Outline != curOut)
                    {
                        bank.Dispose();
                        curSz = wantSz;
                        curOut = cfg.Outline;
                        bank = new FrameBank(curSz, bankFps, curOut);
                        _actualSize = curSz;
                        _totalHandles = bank.TotalHandles;
                        Array.Fill(lastIdx, -1);
                        lastPrev = -1;
                    }
                    if (cfg.ModeIndex != curMode)
                    {
                        curMode = cfg.ModeIndex;
                        if (curMode == 0) SystemParametersInfoW(SPI_SETCURSORS, 0, IntPtr.Zero, 0);
                        Array.Fill(lastIdx, -1);
                        lastPrev = -1;
                    }

                    if (DwmFlush() != 0) Thread.Sleep(7);

                    double targetHz = cfg.Speed switch
                    {
                        ChrdSpeedTier.Cap60 => Math.Min(60.0, hz),
                        ChrdSpeedTier.Cap20 => Math.Min(20.0, hz),
                        _ => hz
                    };
                    if (cfg.Speed != ChrdSpeedTier.NativeVSync && stepSw.Elapsed.TotalSeconds < (1.0 / targetHz) * 0.90)
                        continue;
                    stepSw.Restart();

                    double elapsed = startSw.Elapsed.TotalSeconds;
                    if (curMode > 0)
                    {
                        var r = (ChrdRole)Math.Clamp(curMode - 1, 0, 3);
                        double cyc = r == ChrdRole.Help ? 1.0 : 0.85;
                        var frames = bank.ForRole(r);
                        int idx = (int)((elapsed / cyc % 1.0) * frames.Length) % frames.Length;
                        if (idx != lastPrev)
                        {
                            ApplyFrame(frames[idx], OCR_NORMAL);
                            lastPrev = idx;
                            Interlocked.Increment(ref _framesPushed);
                        }
                    }
                    else
                    {
                        var ci = new CURSORINFO { cbSize = (uint)Marshal.SizeOf<CURSORINFO>() };
                        if (GetCursorInfo(ref ci) && (ci.flags & CURSOR_SHOWING) != 0 && ci.hCursor != IntPtr.Zero)
                        {
                            for (int i = 0; i < roles.Length; i++)
                            {
                                if (ci.hCursor == LoadCursorW(IntPtr.Zero, (IntPtr)roles[i].Ocr))
                                {
                                    var frames = bank.ForRole(roles[i].Role);
                                    int idx = (int)((elapsed / roles[i].Cycle % 1.0) * frames.Length) % frames.Length;
                                    if (idx != lastIdx[i])
                                    {
                                        ApplyFrame(frames[idx], roles[i].Ocr);
                                        lastIdx[i] = idx;
                                        Interlocked.Increment(ref _framesPushed);
                                    }
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            finally
            {
                bank.Dispose();
            }
        }
        finally
        {
            SystemParametersInfoW(SPI_SETCURSORS, 0, IntPtr.Zero, 0);
        }
    }

    public void Dispose() => Stop();
}
