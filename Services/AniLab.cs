using System.Text;

namespace Wch.Services;

public sealed record CurEntryInfo(int Width, int Height, ushort HotX, ushort HotY, string FormatDesc, uint Bytes);

public sealed record CursorInspection(
    string FileName,
    int FileSize,
    bool IsAni,
    string Title,
    string Author,
    uint FrameCount,
    uint StepCount,
    uint JifRate,
    double Fps,
    double CycleMs,
    List<CurEntryInfo> Entries)
{
    public string FormatDetails()
    {
        var sb = new StringBuilder();
        sb.AppendLine($"File   : {FileName} ({FileSize / 1024.0:F1} KB)");
        if (IsAni)
        {
            if (!string.IsNullOrEmpty(Title)) sb.AppendLine($"Title  : {Title}");
            if (!string.IsNullOrEmpty(Author)) sb.AppendLine($"Author : {Author}");
            sb.AppendLine($"Timing : {FrameCount} frames · JifRate={JifRate} ({Fps:F1} FPS · {CycleMs:F0} ms/loop)");
        }
        sb.AppendLine("Embedded DPI Images:");
        foreach (var e in Entries)
            sb.AppendLine($"  • {e.Width,3}×{e.Height,-3} px  hot=({e.HotX},{e.HotY})  {e.FormatDesc}  ({e.Bytes / 1024.0:F1} KB)");
        return sb.ToString().TrimEnd();
    }
}

public static class AniLab
{
    private static ushort U16(ReadOnlySpan<byte> d, int o) => BitConverter.ToUInt16(d.Slice(o, 2));
    private static uint U32(ReadOnlySpan<byte> d, int o) => BitConverter.ToUInt32(d.Slice(o, 4));

    private static List<CurEntryInfo> ParseCur(ReadOnlySpan<byte> d)
    {
        var list = new List<CurEntryInfo>();
        if (d.Length < 6) return list;
        int count = U16(d, 4);
        for (int i = 0; i < count; i++)
        {
            int e = 6 + i * 16;
            if (e + 16 > d.Length) break;
            int w = d[e] == 0 ? 256 : d[e];
            int h = d[e + 1] == 0 ? 256 : d[e + 1];
            ushort hx = U16(d, e + 4);
            ushort hy = U16(d, e + 6);
            uint bytes = U32(d, e + 8);
            int off = (int)U32(d, e + 12);
            string fmt = "Unknown";
            if (off + 4 <= d.Length && d[off] == 0x89 && d[off + 1] == (byte)'P' && d[off + 2] == (byte)'N' && d[off + 3] == (byte)'G')
                fmt = "32-bit RGBA (PNG)";
            else if (off + 16 <= d.Length)
            {
                ushort bpp = U16(d, off + 14);
                fmt = bpp switch { 1 => "1bpp Hardware XOR", 32 => "32-bit BGRA DIB", _ => $"{bpp}bpp DIB" };
            }
            list.Add(new CurEntryInfo(w, h, hx, hy, fmt, bytes));
        }
        return list;
    }

    public static CursorInspection Inspect(string path)
    {
        var data = File.ReadAllBytes(path);
        var name = Path.GetFileName(path);
        ReadOnlySpan<byte> s = data;

        if (s.Length >= 12 && Encoding.ASCII.GetString(s[..4]) == "RIFF" && Encoding.ASCII.GetString(s.Slice(8, 4)) == "ACON")
        {
            int pos = 12;
            uint frames = 0, steps = 0, jif = 1;
            string title = "", author = "";
            List<CurEntryInfo> entries = [];

            while (pos + 8 <= s.Length)
            {
                var cid = Encoding.ASCII.GetString(s.Slice(pos, 4));
                int csz = (int)U32(s, pos + 4);
                int b0 = pos + 8;
                int b1 = Math.Min(b0 + csz, s.Length);
                if (cid == "anih" && b1 - b0 >= 36)
                {
                    frames = U32(s, b0 + 4);
                    steps = U32(s, b0 + 8);
                    jif = Math.Max(1u, U32(s, b0 + 28));
                }
                else if (cid == "LIST" && b1 - b0 >= 4)
                {
                    var lt = Encoding.ASCII.GetString(s.Slice(b0, 4));
                    int sp = b0 + 4;
                    while (sp + 8 <= b1)
                    {
                        var sc = Encoding.ASCII.GetString(s.Slice(sp, 4));
                        int ssz = (int)U32(s, sp + 4);
                        int sb0 = sp + 8;
                        int sb1 = Math.Min(sb0 + ssz, b1);
                        if (lt == "INFO")
                        {
                            var txt = Encoding.UTF8.GetString(s.Slice(sb0, sb1 - sb0)).TrimEnd('\0');
                            if (sc == "INAM") title = txt;
                            else if (sc == "IART") author = txt;
                        }
                        else if (lt == "fram" && sc == "icon" && entries.Count == 0)
                            entries = ParseCur(s.Slice(sb0, sb1 - sb0));
                        sp = sb0 + ssz + (ssz & 1);
                    }
                }
                pos = b0 + csz + (csz & 1);
            }
            double fps = 60.0 / Math.Max(1u, jif);
            uint st = steps > 0 ? steps : Math.Max(1u, frames);
            return new CursorInspection(name, data.Length, true, title, author, frames, st, jif, fps, st * jif * (1000.0 / 60.0), entries);
        }

        if (s.Length >= 6 && U16(s, 2) == 2)
            return new CursorInspection(name, data.Length, false, "", "", 1, 1, 0, 0, 0, ParseCur(s));

        throw new InvalidDataException("Not a valid Windows .cur or .ani cursor file.");
    }

    public static void PatchJifRate(string src, string dst, uint newJif)
    {
        if (newJif == 0) throw new ArgumentOutOfRangeException(nameof(newJif), "JifRate must be >= 1 (max 60 FPS).");
        var data = File.ReadAllBytes(src);
        if (data.Length < 12 || Encoding.ASCII.GetString(data, 0, 4) != "RIFF" || Encoding.ASCII.GetString(data, 8, 4) != "ACON")
            throw new InvalidDataException("Source file is not a valid .ani cursor.");

        int pos = 12;
        bool patched = false;
        var jifBytes = BitConverter.GetBytes(newJif);
        while (pos + 8 <= data.Length)
        {
            var cid = Encoding.ASCII.GetString(data, pos, 4);
            int csz = (int)BitConverter.ToUInt32(data, pos + 4);
            int b0 = pos + 8;
            int b1 = Math.Min(b0 + csz, data.Length);
            if (cid == "anih" && b1 - b0 >= 36)
            {
                Array.Copy(jifBytes, 0, data, b0 + 28, 4);
                patched = true;
            }
            else if (cid == "rate")
            {
                for (int r = b0; r + 4 <= b1; r += 4)
                    Array.Copy(jifBytes, 0, data, r, 4);
            }
            pos = b0 + csz + (csz & 1);
        }
        if (!patched) throw new InvalidDataException("Missing 'anih' chunk in .ani file.");
        File.WriteAllBytes(dst, data);
    }
}
