using System.IO.Compression;
using System.Net.Http;

namespace Wch.Services;

public sealed record SkinCatalogItem(
    string Id,
    string Name,
    string Family,
    string Repo,
    string RepoPath,
    string InstallFolder,
    string Colorway,
    string Series,
    string FormatTag);

public sealed record ZipPackInfo(string Subdir, string DisplayName, int CursorCount);

public static class SkinsHub
{
    private static readonly HttpClient Http = new()
    {
        Timeout = TimeSpan.FromSeconds(45)
    };

    static SkinsHub()
    {
        Http.DefaultRequestHeaders.UserAgent.ParseAdd("WCH/2.5-MatrixLogarithm");
    }

    private static readonly string[] CanonicalFiles =
    [
        "normal.cur", "help.ani", "working.ani", "busy.ani",
        "precision.cur", "text.cur", "handwriting.cur", "unavailable.cur",
        "vertical.cur", "horizontal.cur", "diagonal1.cur", "diagonal2.cur",
        "move.cur", "alternate.cur", "link.ani", "pin.cur", "person.cur"
    ];

    public static List<SkinCatalogItem> BuildCatalog()
    {
        var items = new List<SkinCatalogItem>
        {
            // 9 Super-HD Multi-Size Proximity packs in dotarma/proximity
            new("proximity-dot-white", "Proximity Dot White", "Proximity", "dotarma/proximity", "Proximity-Dot-White", "Proximity-Dot-White", "Dynamic Dot · White", "Proximity", "32/48/64–256px · 60 FPS"),
            new("proximity-dot-black", "Proximity Dot Black", "Proximity", "dotarma/proximity", "Proximity-Dot-Black", "Proximity-Dot-Black", "Dynamic Dot · Black", "Proximity", "32/48/64–256px · 60 FPS"),
            new("proximity-dot-square-white", "Proximity Dot Square White", "Proximity", "dotarma/proximity", "Proximity-Dot-Square-White", "Proximity-Dot-Square-White", "Square Dot · White", "Proximity", "32/48/64–256px · 60 FPS"),
            new("proximity-dot-square-black", "Proximity Dot Square Black", "Proximity", "dotarma/proximity", "Proximity-Dot-Square-Black", "Proximity-Dot-Square-Black", "Square Dot · Black", "Proximity", "32/48/64–256px · 60 FPS"),
            new("proximity-acrylic-frost", "Proximity Acrylic Frost", "Proximity", "dotarma/proximity", "Proximity-Acrylic-Frost", "Proximity-Acrylic-Frost", "Frosted Glass · Light", "Proximity", "32/48/64–256px · 60 FPS"),
            new("proximity-acrylic-smoke", "Proximity Acrylic Smoke", "Proximity", "dotarma/proximity", "Proximity-Acrylic-Smoke", "Proximity-Acrylic-Smoke", "Frosted Glass · Dark", "Proximity", "32/48/64–256px · 60 FPS"),
            new("proximity-solid-white", "Proximity Solid White", "Proximity", "dotarma/proximity", "Proximity-Solid-White", "Proximity-Solid-White", "Solid White", "Proximity", "32/48/64–256px · 60 FPS"),
            new("proximity-solid-black", "Proximity Solid Black", "Proximity", "dotarma/proximity", "Proximity-Solid-Black", "Proximity-Solid-Black", "Solid Black", "Proximity", "32/48/64–256px · 60 FPS"),
            new("proximity-invert", "Proximity Invert HD", "Proximity", "dotarma/proximity", "Proximity-Invert", "Proximity-Invert", "Hardware XOR", "Invert", "32/48/64–256px XOR · 60 FPS"),

            // 4 Super-HD Hardware XOR Invert packs in dotarma/cross-special
            new("special-crossplus-invert", "CrossPlus Invert HD", "CrossPlus", "dotarma/cross-special", "CrossPlus-Invert", "CrossPlus-Invert", "Hardware XOR", "Invert", "256px 1bpp XOR · 60 FPS"),
            new("special-crosspixel-invert", "CrossPixel Invert HD", "CrossPixel", "dotarma/cross-special", "CrossPixel-Invert", "CrossPixel-Invert", "Hardware XOR", "Invert", "256px Pixel XOR · 60 FPS"),
            new("special-crossquare-invert", "Crossquare Invert HD", "Crossquare", "dotarma/cross-special", "Crossquare-Invert", "Crossquare-Invert", "Hardware XOR", "Invert", "256px Square XOR · 60 FPS"),
            new("special-hyphencross-invert", "HyphenCross Invert HD", "HyphenCross", "dotarma/cross-special", "HyphenCross-Invert", "HyphenCross-Invert", "Hardware XOR", "Invert", "256px Horizon XOR · 60 FPS"),

            // Original dotarma/crossplus & dotarma/hyphencross
            new("crossplus-classic", "Cross+ Invert (Classic)", "CrossPlus", "dotarma/crossplus", "CrossPlus-Invert", "CrossPlus-Invert-Classic", "Hardware XOR", "Invert", "1bpp XOR · 60 FPS"),
            new("crossplus-outlined", "Cross+ Invert Outlined", "CrossPlus", "dotarma/crossplus", "CrossPlus-Invert-Outlined", "CrossPlus-Invert-Outlined", "Outlined XOR", "Invert", "1bpp XOR + Rim · 60 FPS"),
            new("hyphencross-obsidian", "HyphenCross Obsidian", "HyphenCross", "dotarma/hyphencross", "HyphenCross-Obsidian", "HyphenCross-Obsidian", "Obsidian", "Standard", "256px RGBA · 60 FPS"),
            new("hyphencross-frost", "HyphenCross Frost", "HyphenCross", "dotarma/hyphencross", "HyphenCross-Frost", "HyphenCross-Frost", "Frost", "Standard", "256px RGBA · 60 FPS"),
        };

        (string Prefix, string Family, string Tag)[] families =
        [
            ("Crossquare", "Crossquare", "256px Square · 60 FPS"),
            ("CrossPixel", "CrossPixel", "256px Pixel · 60 FPS"),
            ("StarCross-Minimalist", "StarCross Minimalist", "256px Minimal ✦ · 60 FPS"),
            ("StarCross", "StarCross", "256px Star ✦ · 60 FPS"),
            ("CrossPlus", "CrossPlus", "256px Solid · 60 FPS"),
            ("HyphenCross", "HyphenCross", "256px Solid · 60 FPS"),
        ];

        (string Series, string Sub)[] seriesList =
        [
            ("Standard", ""),
            ("NoShadows", "NoShadows"),
            ("NoBorders", "NoBorders"),
            ("NoShadows+Borders", "NoShadows+Borders"),
        ];

        foreach (var (prefix, fam, tag) in families)
        foreach (var (series, sub) in seriesList)
        foreach (var color in new[] { "White", "Black" })
        {
            string folder = $"{prefix}-{color}";
            string repoPath = string.IsNullOrEmpty(sub) ? folder : $"{sub}/{folder}";
            string installFolder = string.IsNullOrEmpty(sub) ? folder : $"{folder}-{sub}";
            string schemeName = string.IsNullOrEmpty(sub)
                ? $"{prefix.Replace('-', ' ')} {color}"
                : $"{prefix.Replace('-', ' ')} {color} ({series})";
            string id = $"special-{prefix.ToLowerInvariant()}-{color.ToLowerInvariant()}-{series.ToLowerInvariant().Replace('+', '_')}";
            items.Add(new SkinCatalogItem(id, schemeName, fam, "dotarma/cross-special", repoPath, installFolder, $"Solid {color}", series, tag));
        }

        return items;
    }

    public static async Task<(string Name, int Count)> InstallCrossPackAsync(
        SkinCatalogItem item,
        Action<int, int, string> onProgress,
        CancellationToken ct = default)
    {
        var destDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Cursors", item.InstallFolder);
        Directory.CreateDirectory(destDir);
        var encodedPath = item.RepoPath.Replace("+", "%2B").Replace(" ", "%20");
        var matched = new string[17];

        for (int i = 0; i < CanonicalFiles.Length; i++)
        {
            ct.ThrowIfCancellationRequested();
            string fn = CanonicalFiles[i];
            onProgress(i + 1, 17, fn);
            string url = $"https://raw.githubusercontent.com/{item.Repo}/main/{encodedPath}/{fn}";
            byte[] bytes = await Http.GetByteArrayAsync(url, ct);
            string dst = Path.Combine(destDir, fn);
            await File.WriteAllBytesAsync(dst, bytes, ct);
            matched[i] = dst;
        }

        Win32Cursor.RegisterAndApplyScheme(item.Name, matched);
        return (item.Name, 17);
    }

    private static string Sanitize(string raw)
    {
        var cleaned = new string(raw.Select(c => char.IsLetterOrDigit(c) || c is '-' or '_' or '+' or ' ' or '.' ? c : '_').ToArray()).Trim().Trim('.');
        return string.IsNullOrEmpty(cleaned) ? "Imported-Zip-Skin" : cleaned;
    }

    public static List<ZipPackInfo> InspectZipBytes(byte[] bytes, string fallbackName)
    {
        using var ms = new MemoryStream(bytes);
        using var zip = new ZipArchive(ms, ZipArchiveMode.Read);
        var groups = new SortedDictionary<string, int>(StringComparer.OrdinalIgnoreCase);

        foreach (var e in zip.Entries)
        {
            if (string.IsNullOrEmpty(e.Name)) continue;
            var lower = e.Name.ToLowerInvariant();
            if (!lower.EndsWith(".cur") && !lower.EndsWith(".ani")) continue;
            var norm = e.FullName.Replace('\\', '/');
            int slash = norm.LastIndexOf('/');
            string dir = slash >= 0 ? norm[..slash] : "";
            groups[dir] = groups.GetValueOrDefault(dir) + 1;
        }
        if (groups.Count == 0)
            throw new InvalidOperationException("No .cur or .ani cursor files found inside this .zip archive.");

        var list = new List<ZipPackInfo>();
        foreach (var (dir, cnt) in groups)
        {
            string display;
            if (string.IsNullOrEmpty(dir)) display = Sanitize(fallbackName);
            else
            {
                var parts = dir.TrimEnd('/').Split('/');
                var tail = parts[^1];
                display = parts.Length >= 2 && parts[^2] is "NoShadows" or "NoBorders" or "NoShadows+Borders"
                    ? $"{tail.Replace('-', ' ')} ({parts[^2]})"
                    : Sanitize(tail);
            }
            list.Add(new ZipPackInfo(dir, display, cnt));
        }
        return list;
    }

    public static List<ZipPackInfo> InspectLocalZip(string zipPath) =>
        InspectZipBytes(File.ReadAllBytes(zipPath), Path.GetFileNameWithoutExtension(zipPath));

    public static (string Name, int Count) InstallZipBytes(byte[] bytes, string fallbackName, string? chosenSubdir = null)
    {
        var packs = InspectZipBytes(bytes, fallbackName);
        var chosen = chosenSubdir is not null
            ? packs.First(p => p.Subdir == chosenSubdir)
            : packs.OrderByDescending(p => p.CursorCount).First();

        string installFolder = Sanitize(chosen.DisplayName);
        string destDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Cursors", installFolder);
        Directory.CreateDirectory(destDir);

        var extracted = new List<string>();
        using (var ms = new MemoryStream(bytes))
        using (var zip = new ZipArchive(ms, ZipArchiveMode.Read))
        {
            foreach (var e in zip.Entries)
            {
                if (string.IsNullOrEmpty(e.Name)) continue;
                var lower = e.Name.ToLowerInvariant();
                if (!lower.EndsWith(".cur") && !lower.EndsWith(".ani")) continue;
                var norm = e.FullName.Replace('\\', '/');
                int slash = norm.LastIndexOf('/');
                string dir = slash >= 0 ? norm[..slash] : "";
                if (dir != chosen.Subdir) continue;
                string dst = Path.Combine(destDir, Path.GetFileName(e.Name));
                e.ExtractToFile(dst, true);
                extracted.Add(dst);
            }
        }

        var matched = new string[17];
        int count = 0;
        for (int i = 0; i < Win32Cursor.Roles.Length; i++)
        {
            string? hit = null;
            foreach (var tok in Win32Cursor.Roles[i].MatchTokens)
            {
                hit = extracted.FirstOrDefault(f => Path.GetFileNameWithoutExtension(f).Contains(tok, StringComparison.OrdinalIgnoreCase));
                if (hit is not null) break;
            }
            if (hit is not null) { matched[i] = hit; count++; }
            else matched[i] = "";
        }
        if (count == 0 && extracted.Count > 0) { matched[0] = extracted[0]; count = 1; }
        Win32Cursor.RegisterAndApplyScheme(chosen.DisplayName, matched);
        return (chosen.DisplayName, count);
    }

    public static (string Name, int Count) InstallLocalZip(string zipPath, string? subdir = null) =>
        InstallZipBytes(File.ReadAllBytes(zipPath), Path.GetFileNameWithoutExtension(zipPath), subdir);

    public static async Task<(string Name, int Count)> InstallRemoteZipAsync(string url, CancellationToken ct = default)
    {
        byte[] bytes = await Http.GetByteArrayAsync(url, ct);
        string fallback = Path.GetFileNameWithoutExtension(url.Split('?')[0]);
        if (string.IsNullOrWhiteSpace(fallback)) fallback = "Remote-Zip-Skin";
        return InstallZipBytes(bytes, fallback, null);
    }
}
