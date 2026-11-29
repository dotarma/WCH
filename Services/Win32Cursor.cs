using System.Diagnostics;
using System.Runtime.InteropServices;
using Avalonia;
using Avalonia.Media.Imaging;
using Avalonia.Platform;
using Microsoft.Win32;

namespace Wch.Services;

public enum CurvePreset
{
    WindowsDefault = 0,
    RawLinear1to1 = 1,
    PrecisionLowSens = 2,
    FastFlick = 3
}

public sealed record CursorRole(int Index, string RegName, string DisplayName, uint OcrId, string[] MatchTokens);

public sealed record CursorScheme(string Name, bool IsUser, string[] Paths);

public sealed class CursorState
{
    public int CursorBaseSize { get; set; } = 32;
    public int MouseSpeed { get; set; } = 10;
    public bool EnhancePrecision { get; set; }
    public int HoverWidth { get; set; } = 4;
    public int HoverHeight { get; set; } = 4;
    public int HoverTimeMs { get; set; } = 400;
    public int DoubleClickMs { get; set; } = 500;
    public int DoubleClickWidth { get; set; } = 4;
    public int DoubleClickHeight { get; set; } = 4;
    public bool CursorShadow { get; set; } = true;
    public int MouseTrails { get; set; }
    public bool MouseSonar { get; set; }
    public bool MouseVanish { get; set; } = true;
    public bool SnapToDefault { get; set; }
    public bool ClickLock { get; set; }
    public int ClickLockMs { get; set; } = 1200;
    public bool XMouseTracking { get; set; }
    public bool XMouseAutoRaise { get; set; }
    public int XMouseDelayMs { get; set; }
    public int WheelScrollLines { get; set; } = 3;
    public int WheelScrollChars { get; set; } = 3;
    public bool ContactViz { get; set; } = true;
    public bool GestureViz { get; set; } = true;
    public string ActiveScheme { get; set; } = "Windows Default";
    public CurvePreset CurvePreset { get; set; } = CurvePreset.WindowsDefault;
}

public static class Win32Cursor
{
    private const uint SPIF_BOTH = 0x01 | 0x02;
    private const uint SPI_GETMOUSE = 0x0003;
    private const uint SPI_SETMOUSE = 0x0004;
    private const uint SPI_SETDOUBLECLKWIDTH = 0x001D;
    private const uint SPI_SETDOUBLECLKHEIGHT = 0x001E;
    private const uint SPI_SETDOUBLECLICKTIME = 0x0020;
    private const uint SPI_SETCURSORS = 0x0057;
    private const uint SPI_SETMOUSETRAILS = 0x005D;
    private const uint SPI_GETMOUSETRAILS = 0x005E;
    private const uint SPI_GETSNAPTODEFBUTTON = 0x005F;
    private const uint SPI_SETSNAPTODEFBUTTON = 0x0060;
    private const uint SPI_GETMOUSEHOVERWIDTH = 0x0062;
    private const uint SPI_SETMOUSEHOVERWIDTH = 0x0063;
    private const uint SPI_GETMOUSEHOVERHEIGHT = 0x0064;
    private const uint SPI_SETMOUSEHOVERHEIGHT = 0x0065;
    private const uint SPI_GETMOUSEHOVERTIME = 0x0066;
    private const uint SPI_SETMOUSEHOVERTIME = 0x0067;
    private const uint SPI_GETWHEELSCROLLLINES = 0x0068;
    private const uint SPI_SETWHEELSCROLLLINES = 0x0069;
    private const uint SPI_GETWHEELSCROLLCHARS = 0x006C;
    private const uint SPI_SETWHEELSCROLLCHARS = 0x006D;
    private const uint SPI_GETMOUSESPEED = 0x0070;
    private const uint SPI_SETMOUSESPEED = 0x0071;
    private const uint SPI_GETACTIVEWINDOWTRACKING = 0x1000;
    private const uint SPI_SETACTIVEWINDOWTRACKING = 0x1001;
    private const uint SPI_GETACTIVEWNDTRKZORDER = 0x100C;
    private const uint SPI_SETACTIVEWNDTRKZORDER = 0x100D;
    private const uint SPI_GETCURSORSHADOW = 0x101A;
    private const uint SPI_SETCURSORSHADOW = 0x101B;
    private const uint SPI_GETMOUSESONAR = 0x101C;
    private const uint SPI_SETMOUSESONAR = 0x101D;
    private const uint SPI_GETMOUSECLICKLOCK = 0x101E;
    private const uint SPI_SETMOUSECLICKLOCK = 0x101F;
    private const uint SPI_GETMOUSEVANISH = 0x1020;
    private const uint SPI_SETMOUSEVANISH = 0x1021;
    private const uint SPI_GETACTIVEWNDTRKTIMEOUT = 0x2002;
    private const uint SPI_SETACTIVEWNDTRKTIMEOUT = 0x2003;
    private const uint SPI_GETMOUSECLICKLOCKTIME = 0x2008;
    private const uint SPI_SETMOUSECLICKLOCKTIME = 0x2009;
    private const uint SPI_GETCLIENTAREAANIMATION = 0x1042;

    private const int SM_CXDOUBLECLK = 36;
    private const int SM_CYDOUBLECLK = 37;
    private const uint IMAGE_CURSOR = 2;
    private const uint LR_LOADFROMFILE = 0x0010;
    private const uint DI_NORMAL = 0x0003;

    public static readonly CursorRole[] Roles =
    [
        new(0, "Arrow", "Normal Select", 32512, ["normal", "arrow", "pointer"]),
        new(1, "Help", "Help Select", 32651, ["help"]),
        new(2, "AppStarting", "Working in Background", 32650, ["working", "work", "appstart"]),
        new(3, "Wait", "Busy", 32514, ["busy", "wait"]),
        new(4, "Crosshair", "Precision Select", 32515, ["precision", "cross"]),
        new(5, "IBeam", "Text Select", 32513, ["text", "beam"]),
        new(6, "NWPen", "Handwriting", 32631, ["handwriting", "pen"]),
        new(7, "No", "Unavailable", 32648, ["unavailable", "unavail", "no"]),
        new(8, "SizeNS", "Vertical Resize", 32645, ["vertical", "vert", "ns"]),
        new(9, "SizeWE", "Horizontal Resize", 32644, ["horizontal", "horz", "ew", "we"]),
        new(10, "SizeNWSE", "Diagonal Resize 1", 32642, ["diagonal1", "dgn1", "nwse"]),
        new(11, "SizeNESW", "Diagonal Resize 2", 32643, ["diagonal2", "dgn2", "nesw"]),
        new(12, "SizeAll", "Move", 32646, ["move", "all"]),
        new(13, "UpArrow", "Alternate Select", 32516, ["alternate", "alt", "up"]),
        new(14, "Hand", "Link Select", 32649, ["link", "hand"]),
        new(15, "Pin", "Location Select", 32671, ["pin", "location"]),
        new(16, "Person", "Person Select", 32672, ["person", "user"]),
    ];

    [StructLayout(LayoutKind.Sequential)]
    private struct BITMAPINFOHEADER
    {
        public uint biSize;
        public int biWidth;
        public int biHeight;
        public ushort biPlanes;
        public ushort biBitCount;
        public uint biCompression;
        public uint biSizeImage;
        public int biXPelsPerMeter;
        public int biYPelsPerMeter;
        public uint biClrUsed;
        public uint biClrImportant;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct BITMAPINFO
    {
        public BITMAPINFOHEADER bmiHeader;
        public uint bmiColors;
    }

    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool SystemParametersInfoW(uint uiAction, uint uiParam, IntPtr pvParam, uint fWinIni);

    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool SystemParametersInfoW(uint uiAction, uint uiParam, ref int pvParam, uint fWinIni);

    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool SystemParametersInfoW(uint uiAction, uint uiParam, [In, Out] int[] pvParam, uint fWinIni);

    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern IntPtr SendMessageTimeoutW(
        IntPtr hWnd, uint msg, UIntPtr wParam, string lParam, uint fuFlags, uint uTimeout, out UIntPtr lpdwResult);

    private static readonly IntPtr HWND_BROADCAST = new(0xFFFF);
    private const uint WM_SETTINGCHANGE = 0x001A;
    private const uint SMTO_ABORTIFHUNG = 0x0002;

    [DllImport("user32.dll")]
    private static extern uint GetDoubleClickTime();

    [DllImport("user32.dll")]
    private static extern bool SetDoubleClickTime(uint ms);

    [DllImport("user32.dll")]
    private static extern int GetSystemMetrics(int nIndex);

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern IntPtr LoadImageW(IntPtr hInst, string name, uint type, int cx, int cy, uint fuLoad);

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern IntPtr LoadCursorW(IntPtr hInst, IntPtr lpCursorName);

    [DllImport("user32.dll")]
    private static extern bool DrawIconEx(IntPtr hdc, int x, int y, IntPtr hIcon, int cx, int cy, uint step, IntPtr hbr, uint flags);

    [DllImport("user32.dll")]
    private static extern bool DestroyCursor(IntPtr hCursor);

    [DllImport("user32.dll")]
    private static extern IntPtr GetDC(IntPtr hWnd);

    [DllImport("user32.dll")]
    private static extern int ReleaseDC(IntPtr hWnd, IntPtr hDc);

    [DllImport("gdi32.dll")]
    private static extern IntPtr CreateCompatibleDC(IntPtr hdc);

    [DllImport("gdi32.dll")]
    private static extern bool DeleteDC(IntPtr hdc);

    [DllImport("gdi32.dll")]
    private static extern IntPtr CreateDIBSection(IntPtr hdc, ref BITMAPINFO pbmi, uint usage, out IntPtr ppvBits, IntPtr hSection, uint offset);

    [DllImport("gdi32.dll")]
    private static extern IntPtr SelectObject(IntPtr hdc, IntPtr hObj);

    [DllImport("gdi32.dll")]
    private static extern bool DeleteObject(IntPtr hObj);

    public static double MouseSpeedMultiplier(int speed) => speed switch
    {
        <= 1 => 0.03125, 2 => 0.0625, 3 => 0.125, 4 => 0.25, 5 => 0.375,
        6 => 0.5, 7 => 0.625, 8 => 0.75, 9 => 0.875, 10 => 1.0,
        11 => 1.25, 12 => 1.5, 13 => 1.75, 14 => 2.0, 15 => 2.25,
        16 => 2.5, 17 => 2.75, 18 => 3.0, 19 => 3.25, _ => 3.5
    };

    public static void ReloadSystemCursors()
    {
        SystemParametersInfoW(SPI_SETCURSORS, 0, IntPtr.Zero, SPIF_BOTH);
        SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, UIntPtr.Zero, "Control Panel\\Cursors", SMTO_ABORTIFHUNG, 1000, out _);
    }

    /// Safely restarts Windows Explorer (explorer.exe) and reloads system cursors so shell/taskbar/DWM apply changes immediately.
    public static async Task<string> RestartExplorerAsync(CancellationToken ct = default)
    {
        return await Task.Run(async () =>
        {
            var killed = 0;
            foreach (var proc in Process.GetProcessesByName("explorer"))
            {
                try
                {
                    proc.Kill(entireProcessTree: false);
                    proc.WaitForExit(3000);
                    killed++;
                }
                catch { /* ignore access/race on exiting shell process */ }
                finally { proc.Dispose(); }
            }

            ReloadSystemCursors();
            await Task.Delay(750, ct);

            if (Process.GetProcessesByName("explorer").Length == 0)
            {
                var winDir = Environment.GetFolderPath(Environment.SpecialFolder.Windows);
                var explorerPath = Path.Combine(winDir, "explorer.exe");
                Process.Start(new ProcessStartInfo(explorerPath) { UseShellExecute = true });
                await Task.Delay(800, ct);
            }

            ReloadSystemCursors();
            return killed > 0
                ? $"Restarted Windows Explorer ({killed} instance{(killed > 1 ? "s" : "")}) & refreshed cursors."
                : "Launched Windows Explorer & refreshed cursors.";
        }, ct);
    }

    /// Schedules a clean Windows PC restart via shutdown.exe (only call after explicit user confirmation!).
    public static (bool Ok, string Message) ScheduleComputerRestart(int delaySeconds = 5)
    {
        delaySeconds = Math.Clamp(delaySeconds, 0, 300);
        try
        {
            var psi = new ProcessStartInfo("shutdown.exe", $"/r /t {delaySeconds} /c \"WCH: Restarting Windows to apply cursor changes.\"")
            {
                CreateNoWindow = true,
                UseShellExecute = false,
                RedirectStandardError = true,
                RedirectStandardOutput = true
            };
            using var p = Process.Start(psi);
            if (p is null) return (false, "Could not launch shutdown.exe.");
            p.WaitForExit(4000);
            if (p.ExitCode == 0)
                return (true, delaySeconds == 0 ? "Windows restart initiated." : $"Windows will restart in {delaySeconds}s (click Cancel Reboot to abort).");
            var err = p.StandardError.ReadToEnd().Trim();
            return (false, string.IsNullOrEmpty(err) ? $"shutdown.exe exited with code {p.ExitCode}." : err);
        }
        catch (Exception ex)
        {
            return (false, ex.Message);
        }
    }

    /// Aborts a pending Windows restart scheduled with ScheduleComputerRestart.
    public static (bool Ok, string Message) CancelComputerRestart()
    {
        try
        {
            var psi = new ProcessStartInfo("shutdown.exe", "/a")
            {
                CreateNoWindow = true,
                UseShellExecute = false,
                RedirectStandardError = true,
                RedirectStandardOutput = true
            };
            using var p = Process.Start(psi);
            if (p is null) return (false, "Could not launch shutdown.exe.");
            p.WaitForExit(4000);
            return p.ExitCode == 0
                ? (true, "Cancelled scheduled Windows restart.")
                : (false, "No pending restart to cancel.");
        }
        catch (Exception ex)
        {
            return (false, ex.Message);
        }
    }

    public static bool DetectSystemDarkMode()
    {
        using var k = Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
        return (k?.GetValue("AppsUseLightTheme") is int v) ? v == 0 : true;
    }

    /// Reads Windows OS "Animation effects" setting (`SPI_GETCLIENTAREAANIMATION`) for reduced-motion gating.
    public static bool IsOsAnimationEnabled()
    {
        int enabled = 1;
        return !SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, ref enabled, 0) || enabled != 0;
    }

    public static CursorState ReadState()
    {
        var s = new CursorState();
        int[] mouse = new int[3];
        if (SystemParametersInfoW(SPI_GETMOUSE, 0, mouse, 0))
            s.EnhancePrecision = mouse[2] != 0;

        int speed = 10;
        if (SystemParametersInfoW(SPI_GETMOUSESPEED, 0, ref speed, 0))
            s.MouseSpeed = Math.Clamp(speed, 1, 20);

        int hw = 4, hh = 4, ht = 400;
        SystemParametersInfoW(SPI_GETMOUSEHOVERWIDTH, 0, ref hw, 0);
        SystemParametersInfoW(SPI_GETMOUSEHOVERHEIGHT, 0, ref hh, 0);
        SystemParametersInfoW(SPI_GETMOUSEHOVERTIME, 0, ref ht, 0);
        s.HoverWidth = Math.Clamp(hw, 1, 32);
        s.HoverHeight = Math.Clamp(hh, 1, 32);
        s.HoverTimeMs = Math.Clamp(ht, 50, 1500);

        s.DoubleClickMs = Math.Clamp((int)GetDoubleClickTime(), 100, 900);
        s.DoubleClickWidth = Math.Clamp(GetSystemMetrics(SM_CXDOUBLECLK), 1, 32);
        s.DoubleClickHeight = Math.Clamp(GetSystemMetrics(SM_CYDOUBLECLK), 1, 32);

        int v = 0;
        if (SystemParametersInfoW(SPI_GETCURSORSHADOW, 0, ref v, 0)) s.CursorShadow = v != 0;
        v = 0;
        if (SystemParametersInfoW(SPI_GETMOUSETRAILS, 0, ref v, 0)) s.MouseTrails = v == 1 ? 0 : Math.Clamp(v, 0, 15);
        v = 0;
        if (SystemParametersInfoW(SPI_GETMOUSESONAR, 0, ref v, 0)) s.MouseSonar = v != 0;
        v = 1;
        if (SystemParametersInfoW(SPI_GETMOUSEVANISH, 0, ref v, 0)) s.MouseVanish = v != 0;
        v = 0;
        if (SystemParametersInfoW(SPI_GETSNAPTODEFBUTTON, 0, ref v, 0)) s.SnapToDefault = v != 0;
        v = 0;
        if (SystemParametersInfoW(SPI_GETMOUSECLICKLOCK, 0, ref v, 0)) s.ClickLock = v != 0;
        v = 1200;
        if (SystemParametersInfoW(SPI_GETMOUSECLICKLOCKTIME, 0, ref v, 0)) s.ClickLockMs = Math.Clamp(v, 200, 2500);
        v = 0;
        if (SystemParametersInfoW(SPI_GETACTIVEWINDOWTRACKING, 0, ref v, 0)) s.XMouseTracking = v != 0;
        v = 0;
        if (SystemParametersInfoW(SPI_GETACTIVEWNDTRKZORDER, 0, ref v, 0)) s.XMouseAutoRaise = v != 0;
        v = 0;
        if (SystemParametersInfoW(SPI_GETACTIVEWNDTRKTIMEOUT, 0, ref v, 0)) s.XMouseDelayMs = Math.Clamp(v, 0, 1000);
        v = 3;
        if (SystemParametersInfoW(SPI_GETWHEELSCROLLLINES, 0, ref v, 0)) s.WheelScrollLines = Math.Clamp(v, 1, 20);
        v = 3;
        if (SystemParametersInfoW(SPI_GETWHEELSCROLLCHARS, 0, ref v, 0)) s.WheelScrollChars = Math.Clamp(v, 1, 20);

        using (var k = Registry.CurrentUser.OpenSubKey(@"Control Panel\Cursors"))
        {
            if (k?.GetValue("CursorBaseSize") is int sz) s.CursorBaseSize = Math.Clamp(sz, 16, 256);
            if (k?.GetValue("ContactVisualization") is int cv) s.ContactViz = cv != 0;
            if (k?.GetValue("GestureVisualization") is int gv) s.GestureViz = gv != 0;
            if (k?.GetValue("") is string name && !string.IsNullOrWhiteSpace(name)) s.ActiveScheme = name;
        }
        s.CurvePreset = DetectCurvePreset();
        return s;
    }

    private static (byte[] x, byte[] y) CurveBlobs(CurvePreset preset)
    {
        (double x, double y)[] pts = preset switch
        {
            CurvePreset.RawLinear1to1 => [(0, 0), (1, 1), (4, 4), (12, 12), (40, 40)],
            CurvePreset.PrecisionLowSens => [(0, 0), (0.60, 0.45), (1.80, 1.85), (4.50, 7.20), (40, 140)],
            CurvePreset.FastFlick => [(0, 0), (0.35, 1.60), (1.10, 7.80), (3.20, 34.0), (40, 720)],
            _ => [(0, 0), (0.43, 1.37), (1.25, 5.30), (3.86, 24.30), (40, 568)]
        };
        byte[] bx = new byte[40], by = new byte[40];
        for (int i = 0; i < 5; i++)
        {
            BitConverter.GetBytes((ulong)Math.Round(pts[i].x * 65536.0)).CopyTo(bx, i * 8);
            BitConverter.GetBytes((ulong)Math.Round(pts[i].y * 65536.0)).CopyTo(by, i * 8);
        }
        return (bx, by);
    }

    private static CurvePreset DetectCurvePreset()
    {
        using var k = Registry.CurrentUser.OpenSubKey(@"Control Panel\Mouse");
        if (k?.GetValue("SmoothMouseYCurve") is byte[] y && y.Length == 40)
        {
            foreach (CurvePreset p in Enum.GetValues<CurvePreset>())
            {
                if (CurveBlobs(p).y.SequenceEqual(y)) return p;
            }
        }
        return CurvePreset.WindowsDefault;
    }

    public static void SetCursorBaseSize(int px)
    {
        px = Math.Clamp(px, 16, 256);
        using var k = Registry.CurrentUser.CreateSubKey(@"Control Panel\Cursors");
        k.SetValue("CursorBaseSize", px, RegistryValueKind.DWord);
        ReloadSystemCursors();
    }

    public static void SetMouseSpeed(int speed) =>
        SystemParametersInfoW(SPI_SETMOUSESPEED, 0, (IntPtr)Math.Clamp(speed, 1, 20), SPIF_BOTH);

    public static void SetMouseAccel(bool enabled)
    {
        int[] p = enabled ? [6, 10, 1] : [0, 0, 0];
        SystemParametersInfoW(SPI_SETMOUSE, 0, p, SPIF_BOTH);
    }

    public static void ApplyCurvePreset(CurvePreset preset)
    {
        var (bx, by) = CurveBlobs(preset);
        using var k = Registry.CurrentUser.CreateSubKey(@"Control Panel\Mouse");
        k.SetValue("SmoothMouseXCurve", bx, RegistryValueKind.Binary);
        k.SetValue("SmoothMouseYCurve", by, RegistryValueKind.Binary);
    }

    public static void SetHover(int w, int h, int ms)
    {
        SystemParametersInfoW(SPI_SETMOUSEHOVERWIDTH, (uint)Math.Clamp(w, 1, 32), IntPtr.Zero, SPIF_BOTH);
        SystemParametersInfoW(SPI_SETMOUSEHOVERHEIGHT, (uint)Math.Clamp(h, 1, 32), IntPtr.Zero, SPIF_BOTH);
        SystemParametersInfoW(SPI_SETMOUSEHOVERTIME, (uint)Math.Clamp(ms, 50, 1500), IntPtr.Zero, SPIF_BOTH);
    }

    public static void SetDoubleClick(int ms, int w, int h)
    {
        SetDoubleClickTime((uint)Math.Clamp(ms, 100, 900));
        SystemParametersInfoW(SPI_SETDOUBLECLICKTIME, (uint)Math.Clamp(ms, 100, 900), IntPtr.Zero, SPIF_BOTH);
        SystemParametersInfoW(SPI_SETDOUBLECLKWIDTH, (uint)Math.Clamp(w, 1, 32), IntPtr.Zero, SPIF_BOTH);
        SystemParametersInfoW(SPI_SETDOUBLECLKHEIGHT, (uint)Math.Clamp(h, 1, 32), IntPtr.Zero, SPIF_BOTH);
    }

    public static void SetCursorShadow(bool on) => SystemParametersInfoW(SPI_SETCURSORSHADOW, 0, (IntPtr)(on ? 1 : 0), SPIF_BOTH);
    public static void SetMouseSonar(bool on) => SystemParametersInfoW(SPI_SETMOUSESONAR, 0, (IntPtr)(on ? 1 : 0), SPIF_BOTH);
    public static void SetMouseVanish(bool on) => SystemParametersInfoW(SPI_SETMOUSEVANISH, 0, (IntPtr)(on ? 1 : 0), SPIF_BOTH);
    public static void SetSnapToDefault(bool on) => SystemParametersInfoW(SPI_SETSNAPTODEFBUTTON, on ? 1u : 0u, IntPtr.Zero, SPIF_BOTH);
    public static void SetMouseTrails(int count) => SystemParametersInfoW(SPI_SETMOUSETRAILS, (uint)(count == 1 ? 2 : Math.Clamp(count, 0, 15)), IntPtr.Zero, SPIF_BOTH);

    public static void SetTouchViz(bool contact, bool gesture)
    {
        using var k = Registry.CurrentUser.CreateSubKey(@"Control Panel\Cursors");
        k.SetValue("ContactVisualization", contact ? 1 : 0, RegistryValueKind.DWord);
        k.SetValue("GestureVisualization", gesture ? 31 : 0, RegistryValueKind.DWord);
    }

    public static void SetXMouse(bool track, bool autoRaise, int delayMs)
    {
        SystemParametersInfoW(SPI_SETACTIVEWINDOWTRACKING, 0, (IntPtr)(track ? 1 : 0), SPIF_BOTH);
        SystemParametersInfoW(SPI_SETACTIVEWNDTRKZORDER, 0, (IntPtr)(autoRaise ? 1 : 0), SPIF_BOTH);
        SystemParametersInfoW(SPI_SETACTIVEWNDTRKTIMEOUT, 0, (IntPtr)Math.Clamp(delayMs, 0, 1000), SPIF_BOTH);
    }

    public static void SetClickLock(bool on, int ms)
    {
        SystemParametersInfoW(SPI_SETMOUSECLICKLOCK, 0, (IntPtr)(on ? 1 : 0), SPIF_BOTH);
        SystemParametersInfoW(SPI_SETMOUSECLICKLOCKTIME, 0, (IntPtr)Math.Clamp(ms, 200, 2500), SPIF_BOTH);
    }

    public static void SetWheelScroll(int lines, int chars)
    {
        SystemParametersInfoW(SPI_SETWHEELSCROLLLINES, (uint)Math.Clamp(lines, 1, 20), IntPtr.Zero, SPIF_BOTH);
        SystemParametersInfoW(SPI_SETWHEELSCROLLCHARS, (uint)Math.Clamp(chars, 1, 20), IntPtr.Zero, SPIF_BOTH);
    }

    public static void ResetAllTweaks()
    {
        SetCursorBaseSize(32);
        SetMouseSpeed(10);
        SetMouseAccel(true);
        ApplyCurvePreset(CurvePreset.WindowsDefault);
        SetHover(4, 4, 400);
        SetDoubleClick(500, 4, 4);
        SetCursorShadow(true);
        SetMouseTrails(0);
        SetMouseSonar(false);
        SetMouseVanish(true);
        SetSnapToDefault(false);
        SetClickLock(false, 1200);
        SetXMouse(false, false, 0);
        SetWheelScroll(3, 3);
        SetTouchViz(true, true);
    }

    public static void OpenWindowsSettings(string target)
    {
        ProcessStartInfo psi = target switch
        {
            "additional" or "pointers" => new("control.exe", "main.cpl,,1") { UseShellExecute = true },
            "mouse_cpl" => new("control.exe", "main.cpl") { UseShellExecute = true },
            "win11_pointer" => new("ms-settings:easeofaccess-mousepointer") { UseShellExecute = true },
            "win11_mouse" => new("ms-settings:mousetouchpad") { UseShellExecute = true },
            "cursors_folder" => CreateCursorsFolderPsi(),
            _ => new("control.exe", "main.cpl,,1") { UseShellExecute = true }
        };
        Process.Start(psi);
    }

    private static ProcessStartInfo CreateCursorsFolderPsi()
    {
        var dir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Cursors");
        Directory.CreateDirectory(dir);
        return new ProcessStartInfo(dir) { UseShellExecute = true };
    }

    public static List<CursorScheme> ListSchemes()
    {
        var seen = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
        var list = new List<CursorScheme>();
        void ReadFrom(RegistryKey root, string path, bool isUser)
        {
            using var k = root.OpenSubKey(path);
            if (k is null) return;
            foreach (var name in k.GetValueNames())
            {
                if (string.IsNullOrWhiteSpace(name) || !seen.Add(name)) continue;
                var raw = k.GetValue(name, "", RegistryValueOptions.DoNotExpandEnvironmentNames)?.ToString() ?? "";
                var parts = raw.Split(',').Take(17).Select(s => s.Trim()).ToArray();
                list.Add(new CursorScheme(name, isUser, parts));
            }
        }
        ReadFrom(Registry.CurrentUser, @"Control Panel\Cursors\Schemes", true);
        ReadFrom(Registry.LocalMachine, @"SOFTWARE\Microsoft\Windows\CurrentVersion\Control Panel\Cursors\Schemes", false);
        return list.OrderByDescending(x => x.IsUser).ThenBy(x => x.Name, StringComparer.OrdinalIgnoreCase).ToList();
    }

    public static string[] GetSlotPaths()
    {
        using var k = Registry.CurrentUser.OpenSubKey(@"Control Panel\Cursors");
        return Roles.Select(r => k?.GetValue(r.RegName, "", RegistryValueOptions.DoNotExpandEnvironmentNames)?.ToString() ?? "").ToArray();
    }

    public static void SetSingleSlot(string regName, string filePath)
    {
        using var k = Registry.CurrentUser.CreateSubKey(@"Control Panel\Cursors");
        k.SetValue(regName, filePath, RegistryValueKind.ExpandString);
        ReloadSystemCursors();
    }

    public static void ApplyScheme(CursorScheme scheme)
    {
        using var k = Registry.CurrentUser.CreateSubKey(@"Control Panel\Cursors");
        for (int i = 0; i < Roles.Length; i++)
        {
            var val = i < scheme.Paths.Length ? scheme.Paths[i] : "";
            k.SetValue(Roles[i].RegName, val, RegistryValueKind.ExpandString);
        }
        k.SetValue("", scheme.Name, RegistryValueKind.String);
        k.SetValue("Scheme Source", scheme.IsUser ? 1 : 2, RegistryValueKind.DWord);
        ReloadSystemCursors();
    }

    public static void RegisterAndApplyScheme(string schemeName, string[] matchedPaths)
    {
        using (var ks = Registry.CurrentUser.CreateSubKey(@"Control Panel\Cursors\Schemes"))
            ks.SetValue(schemeName, string.Join(",", matchedPaths), RegistryValueKind.ExpandString);
        ApplyScheme(new CursorScheme(schemeName, true, matchedPaths));
    }

    public static void RestoreDefaultScheme()
    {
        using var k = Registry.CurrentUser.CreateSubKey(@"Control Panel\Cursors");
        foreach (var r in Roles) k.SetValue(r.RegName, "", RegistryValueKind.ExpandString);
        k.SetValue("", "Windows Default", RegistryValueKind.String);
        k.SetValue("Scheme Source", 0, RegistryValueKind.DWord);
        ReloadSystemCursors();
    }

    public static (string Name, int Count) ImportFolder(string srcDir)
    {
        var folderName = Path.GetFileName(srcDir.TrimEnd('\\', '/'));
        if (string.IsNullOrWhiteSpace(folderName)) folderName = "Imported-Pack";
        var destDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Cursors", folderName);
        Directory.CreateDirectory(destDir);

        var files = Directory.GetFiles(srcDir)
            .Where(f => f.EndsWith(".cur", StringComparison.OrdinalIgnoreCase) || f.EndsWith(".ani", StringComparison.OrdinalIgnoreCase))
            .ToList();
        if (files.Count == 0) throw new InvalidOperationException("No .cur or .ani files found in selected folder.");

        var matched = new string[17];
        int count = 0;
        for (int i = 0; i < Roles.Length; i++)
        {
            string? hit = null;
            foreach (var tok in Roles[i].MatchTokens)
            {
                hit = files.FirstOrDefault(f => Path.GetFileNameWithoutExtension(f).Contains(tok, StringComparison.OrdinalIgnoreCase));
                if (hit is not null) break;
            }
            if (hit is not null)
            {
                var dst = Path.Combine(destDir, Path.GetFileName(hit));
                File.Copy(hit, dst, true);
                matched[i] = dst;
                count++;
            }
            else matched[i] = "";
        }
        if (count == 0) throw new InvalidOperationException("Could not match cursor filenames in that folder.");
        RegisterAndApplyScheme(folderName, matched);
        return (folderName, count);
    }

    public static unsafe void RenderCursorPreviewToBitmap(WriteableBitmap wb, string? rawPath, uint ocrId, uint animStep)
    {
        int size = wb.PixelSize.Width;
        var screenDc = GetDC(IntPtr.Zero);
        var memDc = CreateCompatibleDC(screenDc);
        var bmi = new BITMAPINFO
        {
            bmiHeader = new BITMAPINFOHEADER
            {
                biSize = (uint)Marshal.SizeOf<BITMAPINFOHEADER>(),
                biWidth = size,
                biHeight = -size,
                biPlanes = 1,
                biBitCount = 32,
                biCompression = 0
            }
        };
        var hbm = CreateDIBSection(memDc, ref bmi, 0, out var bitsPtr, IntPtr.Zero, 0);
        if (hbm != IntPtr.Zero && bitsPtr != IntPtr.Zero)
        {
            var old = SelectObject(memDc, hbm);
            byte* px = (byte*)bitsPtr;
            int half = size / 2;
            for (int y = 0; y < size; y++)
            {
                for (int x = 0; x < size; x++)
                {
                    int o = (y * size + x) * 4;
                    if (x < half) { px[o] = 246; px[o + 1] = 241; px[o + 2] = 238; px[o + 3] = 255; }
                    else { px[o] = 32; px[o + 1] = 22; px[o + 2] = 19; px[o + 3] = 255; }
                }
            }

            IntPtr hcur = IntPtr.Zero;
            bool owned = false;
            var expanded = string.IsNullOrWhiteSpace(rawPath) ? null : Environment.ExpandEnvironmentVariables(rawPath);
            if (!string.IsNullOrEmpty(expanded) && File.Exists(expanded))
            {
                hcur = LoadImageW(IntPtr.Zero, expanded, IMAGE_CURSOR, size, size, LR_LOADFROMFILE);
                owned = hcur != IntPtr.Zero;
            }
            if (hcur == IntPtr.Zero)
                hcur = LoadCursorW(IntPtr.Zero, (IntPtr)ocrId);

            if (hcur != IntPtr.Zero)
            {
                int pad = Math.Max(4, size / 8);
                int drawSz = size - pad * 2;
                DrawIconEx(memDc, pad, pad, hcur, drawSz, drawSz, animStep, IntPtr.Zero, DI_NORMAL);
                if (owned) DestroyCursor(hcur);
            }

            for (int i = 3; i < size * size * 4; i += 4) px[i] = 255;

            using (var fb = wb.Lock())
                Buffer.MemoryCopy(px, (void*)fb.Address, size * size * 4, size * size * 4);

            SelectObject(memDc, old);
            DeleteObject(hbm);
        }
        DeleteDC(memDc);
        ReleaseDC(IntPtr.Zero, screenDc);
    }

    public static WriteableBitmap CreateBitmap(int size) =>
        new(new PixelSize(size, size), new Vector(96, 96), PixelFormat.Bgra8888, AlphaFormat.Premul);
}
