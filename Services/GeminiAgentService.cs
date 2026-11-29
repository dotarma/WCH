using System.Net.Http;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace Wch.Services;

public sealed record GeminiModelOption(string Id, string Label);

public sealed record GeminiToolLog(string Name, string ArgsSummary, string ResultSummary);

public sealed record GeminiTurnResult(string Text, List<GeminiToolLog> ToolLogs, string? ThoughtSummary = null);

/// Gemini Agent client built on the modern Gemini Interactions API (POST /v1/interactions)
/// with stateful multi-turn function calling and Windows DPAPI local key encryption.
public sealed class GeminiAgentService
{
    private const string InteractionsEndpoint = "https://generativelanguage.googleapis.com/v1/interactions";
    private const int MaxToolRounds = 6;

    public static readonly GeminiModelOption[] AvailableModels =
    [
        new("gemini-4-hydrogen", "Gemini 4 Hydrogen (Default · Fast Agent)"),
        new("gemini-4-argon", "Gemini 4 Argon (Frontier Reasoning)"),
        new("gemini-4-neon", "Gemini 4 Neon (Frontier Intelligence)"),
        new("gemini-4-carbon", "Gemini 4 Carbon (Strongest Reasoning)"),
        new("gemini-3.5-flash-lite", "Gemini 3.5 Flash-Lite (Ultra-Fast)")
    ];

    private static readonly HttpClient Http = new()
    {
        Timeout = TimeSpan.FromSeconds(90)
    };

    private static readonly string KeyFilePath = Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
        "WCH",
        "gemini_key.dpapi");

    private string? _previousInteractionId;

    static GeminiAgentService()
    {
        Http.DefaultRequestHeaders.UserAgent.ParseAdd("WCH/2.5-MatrixLogarithm-GeminiAgent");
    }

    public bool HasConversation => !string.IsNullOrEmpty(_previousInteractionId);

    public void ResetConversation() => _previousInteractionId = null;

    // ---------------- Secure DPAPI API Key Storage ----------------
    [StructLayout(LayoutKind.Sequential)]
    private struct DATA_BLOB
    {
        public int cbData;
        public IntPtr pbData;
    }

    [DllImport("crypt32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    private static extern bool CryptProtectData(
        ref DATA_BLOB pDataIn,
        string? szDataDescr,
        IntPtr pOptionalEntropy,
        IntPtr pvReserved,
        IntPtr pPromptStruct,
        int dwFlags,
        out DATA_BLOB pDataOut);

    [DllImport("crypt32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    private static extern bool CryptUnprotectData(
        ref DATA_BLOB pDataIn,
        IntPtr ppszDataDescr,
        IntPtr pOptionalEntropy,
        IntPtr pvReserved,
        IntPtr pPromptStruct,
        int dwFlags,
        out DATA_BLOB pDataOut);

    [DllImport("kernel32.dll")]
    private static extern IntPtr LocalFree(IntPtr hMem);

    private static byte[] DpapiProtect(byte[] plain)
    {
        var inBlob = new DATA_BLOB { cbData = plain.Length, pbData = Marshal.AllocHGlobal(plain.Length) };
        var outBlob = default(DATA_BLOB);
        try
        {
            Marshal.Copy(plain, 0, inBlob.pbData, plain.Length);
            if (!CryptProtectData(ref inBlob, "WCH Gemini API Key", IntPtr.Zero, IntPtr.Zero, IntPtr.Zero, 0x01, out outBlob))
                throw new InvalidOperationException($"DPAPI CryptProtectData failed (0x{Marshal.GetLastWin32Error():X}).");
            var res = new byte[outBlob.cbData];
            Marshal.Copy(outBlob.pbData, res, 0, outBlob.cbData);
            return res;
        }
        finally
        {
            Marshal.FreeHGlobal(inBlob.pbData);
            if (outBlob.pbData != IntPtr.Zero) LocalFree(outBlob.pbData);
        }
    }

    private static byte[] DpapiUnprotect(byte[] cipher)
    {
        var inBlob = new DATA_BLOB { cbData = cipher.Length, pbData = Marshal.AllocHGlobal(cipher.Length) };
        var outBlob = default(DATA_BLOB);
        try
        {
            Marshal.Copy(cipher, 0, inBlob.pbData, cipher.Length);
            if (!CryptUnprotectData(ref inBlob, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero, 0x01, out outBlob))
                throw new InvalidOperationException($"DPAPI CryptUnprotectData failed (0x{Marshal.GetLastWin32Error():X}).");
            var res = new byte[outBlob.cbData];
            Marshal.Copy(outBlob.pbData, res, 0, outBlob.cbData);
            return res;
        }
        finally
        {
            Marshal.FreeHGlobal(inBlob.pbData);
            if (outBlob.pbData != IntPtr.Zero) LocalFree(outBlob.pbData);
        }
    }

    public static void SaveApiKey(string apiKey)
    {
        var trimmed = apiKey.Trim();
        if (string.IsNullOrEmpty(trimmed))
            throw new ArgumentException("API key cannot be empty.", nameof(apiKey));
        var dir = Path.GetDirectoryName(KeyFilePath)!;
        Directory.CreateDirectory(dir);
        var encrypted = DpapiProtect(Encoding.UTF8.GetBytes(trimmed));
        File.WriteAllBytes(KeyFilePath, encrypted);
    }

    public static void ClearSavedApiKey()
    {
        if (File.Exists(KeyFilePath)) File.Delete(KeyFilePath);
    }

    public static (string? Key, string Source) ResolveApiKey()
    {
        try
        {
            if (File.Exists(KeyFilePath))
            {
                var raw = File.ReadAllBytes(KeyFilePath);
                var plain = Encoding.UTF8.GetString(DpapiUnprotect(raw)).Trim();
                if (!string.IsNullOrEmpty(plain))
                    return (plain, "Saved (DPAPI)");
            }
        }
        catch { /* ignore corrupted key file and fall back to env */ }

        var envKey = Environment.GetEnvironmentVariable("GEMINI_API_KEY")?.Trim();
        if (!string.IsNullOrEmpty(envKey))
            return (envKey, "Env: GEMINI_API_KEY");

        return (null, "Not configured");
    }

    // ---------------- System Prompt & Tool Declarations ----------------
    private static string BuildSystemInstruction()
    {
        var uiLang = AppStrings.IsVi ? "Vietnamese (Tiếng Việt)" : "English";
        return $$"""
        You are the built-in Gemini Agent inside WCH (Windows Cursor Helper), a native Windows 11 cursor utility.
        Current UI language: {{uiLang}}. Respond concisely in the same language the user writes in (English or Vietnamese; default to {{uiLang}} if ambiguous).
        You have direct tools to inspect and modify Windows cursor size (16-256px), mouse speed/acceleration/curves,
        pointer effects & X-Mouse, install any of the 65 Proximity & Cross Series cursor packs, control the built-in
        CHRD 144Hz+ DWM VSync hardware-XOR engine, open Windows pointer settings (main.cpl), restart Windows Explorer
        to immediately apply stubborn shell cursor changes, or open the Windows PC restart confirmation dialog.

        Guidelines:
        - Call tools proactively whenever the user asks to inspect, tweak, install a pack, start CHRD, or restart Explorer.
        - Before claiming current state, call get_cursor_status.
        - When the user asks to install a skin/pack, call list_cursor_skins first if unsure of the exact pack ID/name, then call install_cursor_skin.
        - After changing cursor size or applying skins on Windows 11, offer restart_explorer if the user reports Explorer/taskbar hasn't refreshed.
        - Never reboot the PC without user consent; request_pc_restart always prompts the user with a native confirmation dialog first.
        - Keep replies brief, friendly, and directly grounded in the actual tool outputs.
        """;
    }

    private static JsonArray BuildToolDeclarations()
    {
        static JsonObject Fn(string name, string desc, JsonObject properties, params string[] required)
        {
            var reqArr = new JsonArray();
            foreach (var r in required) reqArr.Add(r);
            var schema = new JsonObject
            {
                ["type"] = "object",
                ["properties"] = properties
            };
            if (reqArr.Count > 0) schema["required"] = reqArr;
            return new JsonObject
            {
                ["type"] = "function",
                ["name"] = name,
                ["description"] = desc,
                ["parameters"] = schema
            };
        }

        static JsonObject Prop(string type, string desc) => new() { ["type"] = type, ["description"] = desc };

        return new JsonArray
        {
            Fn("get_cursor_status",
                "Reads the current Windows cursor configuration (size, mouse speed, accel, curve preset, active scheme, effects, CHRD status & monitor Hz).",
                new JsonObject()),

            Fn("set_cursor_size",
                "Sets Windows CursorBaseSize in pixels (16 to 256) and reloads system cursors immediately.",
                new JsonObject { ["size_px"] = Prop("integer", "Cursor size in pixels (16..256). Common sizes: 32, 48, 64, 96.") },
                "size_px"),

            Fn("set_mouse_speed",
                "Sets Windows mouse speed (1..20, 10 = 1.0x), optional Enhance Pointer Precision, and optional SmoothMouse curve preset.",
                new JsonObject
                {
                    ["speed"] = Prop("integer", "Windows mouse speed from 1 to 20 (10 is default 1.00x)."),
                    ["enhance_precision"] = Prop("boolean", "True to enable acceleration, false for Raw 1:1."),
                    ["curve_preset"] = Prop("string", "Optional curve preset: windows_default, raw_linear, precision_low_sens, or fast_flick.")
                }),

            Fn("set_cursor_effects",
                "Updates hidden Windows pointer effects and X-Mouse settings.",
                new JsonObject
                {
                    ["shadow"] = Prop("boolean", "Enable or disable pointer drop shadow."),
                    ["trails"] = Prop("integer", "Pointer trails length (0 = off, 2..15 = on)."),
                    ["sonar"] = Prop("boolean", "Press Ctrl to ping pointer location."),
                    ["vanish"] = Prop("boolean", "Hide pointer while typing."),
                    ["snap_to_default"] = Prop("boolean", "Automatically move pointer to default dialog button."),
                    ["xmouse_tracking"] = Prop("boolean", "X-Mouse focus follows mouse."),
                    ["xmouse_auto_raise"] = Prop("boolean", "X-Mouse automatically raises hovered window.")
                }),

            Fn("list_cursor_skins",
                "Lists available downloadable cursor packs (Proximity, CrossPlus, CrossPixel, Crossquare, HyphenCross, StarCross, Invert HD, NoShadows/NoBorders) and installed Windows schemes.",
                new JsonObject
                {
                    ["query"] = Prop("string", "Optional filter keyword, e.g. 'proximity', 'square', 'invert', 'acrylic', 'pixel'."),
                    ["series"] = Prop("string", "Optional series filter: All, Proximity, Invert, Standard, NoShadows, NoBorders, NoShadows+Borders.")
                }),

            Fn("install_cursor_skin",
                "Downloads and applies a cursor pack from the Proximity / Cross Series catalog, or applies an already installed Windows cursor scheme by name or ID.",
                new JsonObject
                {
                    ["name_or_id"] = Prop("string", "Pack ID or name (e.g. 'proximity-dot-square-white', 'Proximity Acrylic Frost', 'CrossPlus Invert HD').")
                },
                "name_or_id"),

            Fn("restore_default_cursors",
                "Restores the default Windows cursor scheme, and optionally resets all pointer tweaks (size/speed/effects) back to Windows defaults.",
                new JsonObject
                {
                    ["reset_tweaks"] = Prop("boolean", "If true, also resets size to 32px, speed to 10, and default effects.")
                }),

            Fn("control_chrd",
                "Controls WCH's built-in CHRD 144Hz+ DWM VSync hardware-XOR cursor engine.",
                new JsonObject
                {
                    ["action"] = Prop("string", "Action to perform: start, stop, or self_test."),
                    ["mode"] = Prop("string", "Optional mode: smart, working, busy, link, or help."),
                    ["speed"] = Prop("string", "Optional speed tier: native_vsync, cap_60, or cap_20."),
                    ["size_px"] = Prop("integer", "Optional size: 0 (auto DPI), 32, 48, 64, 96, or 128."),
                    ["outline"] = Prop("boolean", "Optional 1px black outline around XOR cursor.")
                },
                "action"),

            Fn("open_windows_settings",
                "Opens a native Windows pointer/cursor settings window or folder.",
                new JsonObject
                {
                    ["target"] = Prop("string", "Target: additional (main.cpl Pointers), win11_pointer (Settings app), or cursors_folder.")
                },
                "target"),

            Fn("restart_explorer",
                "Safely restarts Windows Explorer (explorer.exe) and reloads the system cursor cache so stubborn taskbar/shell cursor changes apply immediately without rebooting.",
                new JsonObject()),

            Fn("request_pc_restart",
                "Shows WCH's native confirmation dialog asking the user to approve a Windows PC restart to apply system changes. Never reboots without user click.",
                new JsonObject
                {
                    ["delay_seconds"] = Prop("integer", "Countdown delay in seconds after user confirms (default 5).")
                })
        };
    }

    // ---------------- Interactions API Agentic Loop ----------------
    public async Task<GeminiTurnResult> SendAsync(
        string userMessage,
        string modelId,
        Func<string, JsonObject, CancellationToken, Task<string>> executeToolAsync,
        Action<GeminiToolLog>? onToolExecuted = null,
        CancellationToken ct = default)
    {
        var (apiKey, _) = ResolveApiKey();
        if (string.IsNullOrWhiteSpace(apiKey))
            throw new InvalidOperationException(AppStrings.T(
                "No Gemini API key configured. Enter your API key above (or set the GEMINI_API_KEY environment variable).",
                "Chưa có Gemini API Key. Hãy nhập API key phía trên (hoặc đặt biến môi trường GEMINI_API_KEY)."));

        var toolLogs = new List<GeminiToolLog>();
        var tools = BuildToolDeclarations();
        var sysPrompt = BuildSystemInstruction();

        JsonNode currentInput = JsonValue.Create(userMessage)!;
        string? latestThought = null;

        for (int round = 0; round <= MaxToolRounds; round++)
        {
            var payload = new JsonObject
            {
                ["model"] = string.IsNullOrWhiteSpace(modelId) ? AvailableModels[0].Id : modelId,
                ["system_instruction"] = sysPrompt,
                ["input"] = currentInput.DeepClone(),
                ["tools"] = tools.DeepClone()
            };
            if (!string.IsNullOrEmpty(_previousInteractionId))
                payload["previous_interaction_id"] = _previousInteractionId;

            using var req = new HttpRequestMessage(HttpMethod.Post, InteractionsEndpoint);
            req.Headers.Add("x-goog-api-key", apiKey);
            req.Content = new StringContent(payload.ToJsonString(), Encoding.UTF8, "application/json");

            using var resp = await Http.SendAsync(req, ct);
            var body = await resp.Content.ReadAsStringAsync(ct);

            if (!resp.IsSuccessStatusCode)
            {
                var errMsg = ExtractApiError(body, (int)resp.StatusCode);
                throw new InvalidOperationException(errMsg);
            }

            var root = JsonNode.Parse(body)?.AsObject()
                ?? throw new InvalidOperationException("Gemini API returned an empty response.");

            if (root["id"]?.GetValue<string>() is string interactionId && !string.IsNullOrEmpty(interactionId))
                _previousInteractionId = interactionId;

            var steps = root["steps"]?.AsArray();
            var executedCallIds = new HashSet<string>(StringComparer.Ordinal);
            var pendingCalls = new List<(string Id, string Name, JsonObject Args)>();
            var textParts = new List<string>();
            var thoughtParts = new List<string>();

            if (steps is not null)
            {
                foreach (var sNode in steps)
                {
                    if (sNode is not JsonObject step) continue;
                    var type = step["type"]?.GetValue<string>();
                    if (type == "function_result" && step["call_id"]?.GetValue<string>() is string doneId)
                        executedCallIds.Add(doneId);
                }

                foreach (var sNode in steps)
                {
                    if (sNode is not JsonObject step) continue;
                    var type = step["type"]?.GetValue<string>();
                    if (type == "function_call")
                    {
                        var callId = step["id"]?.GetValue<string>() ?? Guid.NewGuid().ToString("N");
                        if (executedCallIds.Contains(callId)) continue;
                        var fnName = step["name"]?.GetValue<string>() ?? "";
                        var fnArgs = step["arguments"] as JsonObject ?? new JsonObject();
                        pendingCalls.Add((callId, fnName, fnArgs));
                    }
                    else if (type == "model_output" && step["content"] is JsonArray contentArr)
                    {
                        foreach (var cNode in contentArr)
                        {
                            if (cNode is JsonObject cObj && cObj["type"]?.GetValue<string>() == "text")
                            {
                                var t = cObj["text"]?.GetValue<string>();
                                if (!string.IsNullOrEmpty(t)) textParts.Add(t);
                            }
                        }
                    }
                    else if (type == "thought" && step["summary"] is JsonArray sumArr)
                    {
                        foreach (var tNode in sumArr)
                        {
                            if (tNode is JsonObject tObj && tObj["text"]?.GetValue<string>() is string tt && !string.IsNullOrWhiteSpace(tt))
                                thoughtParts.Add(tt.Trim());
                        }
                    }
                }
            }

            if (thoughtParts.Count > 0)
                latestThought = string.Join(" ", thoughtParts);

            if (pendingCalls.Count == 0 || round == MaxToolRounds)
            {
                var finalText = string.Join("\n\n", textParts).Trim();
                if (string.IsNullOrEmpty(finalText))
                    finalText = toolLogs.Count > 0 ? "Done." : "(Empty response from Gemini)";
                return new GeminiTurnResult(finalText, toolLogs, latestThought);
            }

            // Execute requested local WCH tools and send function_result steps back
            var resultsArray = new JsonArray();
            foreach (var (callId, fnName, fnArgs) in pendingCalls)
            {
                string resultJson;
                try
                {
                    resultJson = await executeToolAsync(fnName, fnArgs, ct);
                }
                catch (Exception ex)
                {
                    resultJson = JsonSerializer.Serialize(new { ok = false, error = ex.Message });
                }

                var argsSummary = SummarizeArgs(fnArgs);
                var resultSummary = SummarizeResult(resultJson);
                var log = new GeminiToolLog(fnName, argsSummary, resultSummary);
                toolLogs.Add(log);
                onToolExecuted?.Invoke(log);

                resultsArray.Add(new JsonObject
                {
                    ["type"] = "function_result",
                    ["name"] = fnName,
                    ["call_id"] = callId,
                    ["result"] = new JsonArray
                    {
                        new JsonObject
                        {
                            ["type"] = "text",
                            ["text"] = resultJson
                        }
                    }
                });
            }

            currentInput = resultsArray;
        }

        return new GeminiTurnResult("Reached max tool call steps.", toolLogs, latestThought);
    }

    private static string SummarizeArgs(JsonObject args)
    {
        if (args.Count == 0) return "";
        var parts = new List<string>();
        foreach (var kv in args)
        {
            var val = kv.Value?.ToJsonString() ?? "null";
            if (val.Length > 36) val = val[..33] + "...";
            parts.Add($"{kv.Key}={val}");
        }
        return string.Join(", ", parts);
    }

    private static string SummarizeResult(string json)
    {
        try
        {
            var obj = JsonNode.Parse(json)?.AsObject();
            if (obj is not null)
            {
                if (obj["message"]?.GetValue<string>() is string msg) return msg;
                if (obj["error"]?.GetValue<string>() is string err) return $"Error: {err}";
                if (obj["ok"]?.GetValue<bool>() is bool ok) return ok ? "OK" : "Failed";
            }
        }
        catch { /* fall back to raw snippet */ }
        return json.Length > 72 ? json[..69] + "..." : json;
    }

    private static string ExtractApiError(string body, int statusCode)
    {
        try
        {
            var node = JsonNode.Parse(body);
            var msg = node?["error"]?["message"]?.GetValue<string>();
            if (!string.IsNullOrWhiteSpace(msg))
                return $"Gemini API ({statusCode}): {msg}";
        }
        catch { /* ignore JSON parse failure */ }
        return $"Gemini API request failed (HTTP {statusCode}).";
    }
}
