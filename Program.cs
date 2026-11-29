using Avalonia;
using Wch.Services;

namespace Wch;

public static class Program
{
    public static string InitialTheme { get; private set; } = "system";
    public static string InitialPage { get; private set; } = "pointer";
    public static int? AutoCloseMs { get; private set; }

    [STAThread]
    public static int Main(string[] args)
    {
        if (args.Contains("--chrd-self-test"))
        {
            var rep = ChrdEngine.RunSelfTest(new ChrdConfig(0, ChrdSpeedTier.NativeVSync, 0, false));
            return rep.Ok ? 0 : 1;
        }

        if (args.Contains("--light")) InitialTheme = "light";
        else if (args.Contains("--dark")) InitialTheme = "dark";

        if (args.Contains("--smoke-test")) AutoCloseMs = 1500;
        else if (args.Contains("--preview-capture")) AutoCloseMs = 3400;

        for (int i = 0; i < args.Length - 1; i++)
        {
            if (args[i] == "--page")
                InitialPage = args[i + 1].ToLowerInvariant();
            else if (args[i] == "--lang")
                AppStrings.SetLang(args[i + 1], persist: false);
        }

        BuildAvaloniaApp().StartWithClassicDesktopLifetime(args);
        return 0;
    }

    public static AppBuilder BuildAvaloniaApp() =>
        AppBuilder.Configure<App>()
            .UsePlatformDetect()
            .WithInterFont()
            .LogToTrace();
}
