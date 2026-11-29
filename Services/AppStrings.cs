namespace Wch.Services;

/// Lightweight persisted EN/VI localization helper for WCH (defaults to English).
public static class AppStrings
{
    private static readonly string LangPrefPath = Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
        "WCH",
        "lang.txt");

    public static string CurrentLang { get; private set; } = LoadSavedLang();

    public static bool IsVi => CurrentLang == "vi";

    public static void SetLang(string lang, bool persist = true)
    {
        CurrentLang = string.Equals(lang, "vi", StringComparison.OrdinalIgnoreCase) ? "vi" : "en";
        if (!persist) return;
        try
        {
            Directory.CreateDirectory(Path.GetDirectoryName(LangPrefPath)!);
            File.WriteAllText(LangPrefPath, CurrentLang);
        }
        catch { /* ignore preference write error */ }
    }

    public static void ToggleLang() => SetLang(IsVi ? "en" : "vi", persist: true);

    private static string LoadSavedLang()
    {
        try
        {
            if (File.Exists(LangPrefPath))
            {
                var raw = File.ReadAllText(LangPrefPath).Trim();
                if (raw.Equals("vi", StringComparison.OrdinalIgnoreCase)) return "vi";
            }
        }
        catch { /* default to English */ }
        return "en";
    }

    public static string T(string en, string vi) => IsVi ? vi : en;
}
