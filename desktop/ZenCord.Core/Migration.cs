using System.Text.Json;
using System.Text.RegularExpressions;

namespace ZenCord.Core;

public sealed record PluginRow(string Name, bool Enabled, string Status, string? Target, string Note);
public sealed record MigrationReport(int SchemaVersion, int Total, int Enabled, int Disabled, IReadOnlyList<PluginRow> Rows);

public static partial class Migration
{
    public const int MaxBytes = 2 * 1024 * 1024;
    public const int MaxEntries = 5000;

    private static readonly Dictionary<string, string> Catalog = new(StringComparer.Ordinal)
    {
        ["CallTimer"] = "call-timer", ["DisableCallIdle"] = "disable-call-idle",
        ["ReadAllNotificationsButton"] = "read-all", ["SilentTyping"] = "silent-typing",
        ["TypingIndicator"] = "typing-indicator", ["NoTrack"] = "no-telemetry",
        ["ClearURLs"] = "clear-urls", ["NoReplyMention"] = "no-reply-mention",
        ["BiggerStreamPreview"] = "bigger-stream-preview", ["MemberCount"] = "member-count",
        ["ViewIcons"] = "view-icons", ["GameActivityToggle"] = "game-activity-toggle",
        ["NoF1"] = "no-f1", ["SendTimestamps"] = "send-timestamps", ["TextReplace"] = "text-replace",
        ["NoBlockedMessages"] = "no-blocked-messages", ["NotificationVolume"] = "notification-volume",
        ["AlwaysExpandRoles"] = "always-expand-roles", ["NoPendingCount"] = "no-pending-count",
        ["NoProfileThemes"] = "no-profile-themes", ["GifPaste"] = "gif-paste",
        ["CtrlEnterSend"] = "ctrl-enter-send", ["MoreQuickReactions"] = "more-quick-reactions",
        ["NewGuildSettings"] = "new-guild-settings", ["ServerListIndicators"] = "server-list-indicators",
        ["ShowMeYourName"] = "show-me-your-name", ["ShowTimeoutDuration"] = "show-timeout-duration",
        ["SilentMessageToggle"] = "silent-message-toggle", ["UnsuppressEmbeds"] = "unsuppress-embeds",
        ["ViewRaw"] = "view-raw", ["ReverseImageSearch"] = "reverse-image-search"
    };
    private static readonly HashSet<string> Infrastructure = new(StringComparer.Ordinal)
    {
        "ChatInputButtonAPI", "CommandsAPI", "DynamicImageModalAPI", "MemberListDecoratorsAPI",
        "MessageAccessoriesAPI", "MessageDecorationsAPI", "MessageEventsAPI", "MessagePopoverAPI",
        "MessageUpdaterAPI", "ServerListAPI", "UserSettingsAPI", "BadgeAPI", "ContextMenuAPI",
        "NoticesAPI", "Settings", "SupportHelper", "ConcatenatedComponentExtractor", "FixDiscordCss", "CrashHandler"
    };
    private static readonly HashSet<string> Review = new(StringComparer.Ordinal)
    {
        "FakeNitro", "MessageLogger", "ShowHiddenThings", "ShowHiddenChannels", "YoutubeAdblock", "SpotifyCrack"
    };

    [GeneratedRegex(@"\A[A-Za-z0-9_-]{1,100}\z", RegexOptions.CultureInvariant)]
    private static partial Regex PluginName();

    private static JsonElement RequiredUnique(JsonElement obj, string name)
    {
        if (obj.ValueKind != JsonValueKind.Object)
            throw new InvalidDataException("Expected an object.");
        JsonElement value = default;
        var seen = false;
        foreach (var prop in obj.EnumerateObject())
        {
            if (!prop.NameEquals(name)) continue;
            if (seen) throw new InvalidDataException("Duplicate settings field.");
            value = prop.Value;
            seen = true;
        }
        if (!seen) throw new InvalidDataException("Missing required settings field.");
        return value;
    }

    public static MigrationReport ReadFile(string path)
    {
        using var stream = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.Read);
        if (stream.Length > MaxBytes) throw new InvalidDataException("Settings exceed 2 MiB.");
        var data = new byte[(int)stream.Length];
        stream.ReadExactly(data);
        if (stream.ReadByte() != -1) throw new InvalidDataException("Settings changed while being read.");
        try { return Parse(data); }
        finally { Array.Clear(data); }
    }

    public static MigrationReport Parse(ReadOnlyMemory<byte> data)
    {
        if (data.Length > MaxBytes) throw new InvalidDataException("Settings exceed 2 MiB.");
        if (data.Span.StartsWith(new byte[] { 0xef, 0xbb, 0xbf })) data = data[3..];

        using var doc = JsonDocument.Parse(data, new JsonDocumentOptions { MaxDepth = 32 });
        var plugins = RequiredUnique(doc.RootElement, "plugins");
        if (plugins.ValueKind != JsonValueKind.Object) throw new InvalidDataException("Expected a plugins object.");
        var names = new HashSet<string>(StringComparer.Ordinal);
        var rows = new List<PluginRow>();

        foreach (var entry in plugins.EnumerateObject())
        {
            if (rows.Count >= MaxEntries) throw new InvalidDataException("Too many plugins.");
            if (!PluginName().IsMatch(entry.Name) || !names.Add(entry.Name))
                throw new InvalidDataException("Invalid or duplicate plugin name.");

            var value = RequiredUnique(entry.Value, "enabled");
            if (value.ValueKind is not (JsonValueKind.True or JsonValueKind.False))
                throw new InvalidDataException("Expected a boolean enabled flag.");

            var enabled = value.GetBoolean();
            var status = "unmapped";
            string? target = null;
            var note = "No verified native counterpart.";

            if (Infrastructure.Contains(entry.Name))
            {
                status = "infrastructure";
                note = "Vencord-specific component; do not migrate.";
            }
            else if (Review.Contains(entry.Name))
            {
                status = "review-required";
                note = "Not implemented or recommended for automatic migration.";
            }
            else if (entry.Name == "DirectFileDownload")
            {
                status = "partial";
                target = "zencord-attachment-actions.js";
                note = "Legacy host prototype; browser opening only, not forced download.";
            }
            else if (entry.Name == "UnlockedAvatarZoom")
            {
                status = "partial";
                target = "view-icons";
                note = "Upstream avatar viewing/saving; zoom parity unverified.";
            }
            else if (Catalog.TryGetValue(entry.Name, out var candidate))
            {
                status = "upstream-candidate";
                target = candidate;
                note = "Upstream directory verified; not installed by ZenCord Desktop.";
            }

            if (entry.Name == "SilentTyping" && enabled &&
                entry.Value.TryGetProperty("isEnabled", out var suppress) && suppress.ValueKind == JsonValueKind.False)
                note += " Suppression was off; keep it off unless explicitly requested.";

            rows.Add(new PluginRow(entry.Name, enabled, status, target, note));
        }
        var sorted = rows.OrderBy(r => r.Name, StringComparer.OrdinalIgnoreCase)
            .ThenBy(r => r.Name, StringComparer.Ordinal).ToArray();
        var active = sorted.Count(r => r.Enabled);
        return new MigrationReport(1, sorted.Length, active, sorted.Length - active, sorted);
    }

    public static string Export(MigrationReport report) => JsonSerializer.Serialize(report,
        new JsonSerializerOptions { PropertyNamingPolicy = JsonNamingPolicy.CamelCase, WriteIndented = true });
}
