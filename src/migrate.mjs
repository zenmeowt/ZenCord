// Verified directory names, not runtime test results. No upstream code is bundled.
const catalog = new Map(Object.entries({
  CallTimer: 'call-timer', DisableCallIdle: 'disable-call-idle',
  ReadAllNotificationsButton: 'read-all', SilentTyping: 'silent-typing',
  TypingIndicator: 'typing-indicator', NoTrack: 'no-telemetry',
  ClearURLs: 'clear-urls', NoReplyMention: 'no-reply-mention',
  BiggerStreamPreview: 'bigger-stream-preview', MemberCount: 'member-count',
  ViewIcons: 'view-icons', GameActivityToggle: 'game-activity-toggle',
  NoF1: 'no-f1', SendTimestamps: 'send-timestamps', TextReplace: 'text-replace',
  NoBlockedMessages: 'no-blocked-messages', NotificationVolume: 'notification-volume',
  AlwaysExpandRoles: 'always-expand-roles', NoPendingCount: 'no-pending-count',
  NoProfileThemes: 'no-profile-themes', GifPaste: 'gif-paste',
  CtrlEnterSend: 'ctrl-enter-send', MoreQuickReactions: 'more-quick-reactions',
  NewGuildSettings: 'new-guild-settings', ServerListIndicators: 'server-list-indicators',
  ShowMeYourName: 'show-me-your-name', ShowTimeoutDuration: 'show-timeout-duration',
  SilentMessageToggle: 'silent-message-toggle', UnsuppressEmbeds: 'unsuppress-embeds',
  ViewRaw: 'view-raw', ReverseImageSearch: 'reverse-image-search'
}));
const infrastructure = new Set(['ChatInputButtonAPI','CommandsAPI','DynamicImageModalAPI','MemberListDecoratorsAPI','MessageAccessoriesAPI','MessageDecorationsAPI','MessageEventsAPI','MessagePopoverAPI','MessageUpdaterAPI','ServerListAPI','UserSettingsAPI','BadgeAPI','ContextMenuAPI','NoticesAPI','Settings','SupportHelper','ConcatenatedComponentExtractor','FixDiscordCss','CrashHandler']);
const review = new Set(['FakeNitro','MessageLogger','ShowHiddenThings','ShowHiddenChannels','YoutubeAdblock','SpotifyCrack']);
const partial = new Map([
  ['DirectFileDownload', ['zencord-attachment-actions.js', 'Open attachment in browser; not forced download.']],
  ['UnlockedAvatarZoom', ['view-icons', 'Avatar viewing/saving only; zoom behavior unverified.']]
]);
const record = v => v !== null && typeof v === 'object' && !Array.isArray(v);
export const MAX_SETTINGS_BYTES = 2 * 1024 * 1024;
export function parseSettings(raw) {
  if (typeof raw !== 'string' || new TextEncoder().encode(raw).length > MAX_SETTINGS_BYTES) throw new Error('Settings exceed size limit or are not text');
  let data; try { data = JSON.parse(raw); } catch { throw new Error('Invalid JSON'); }
  if (!record(data) || !Object.hasOwn(data, 'plugins') || !record(data.plugins)) throw new Error('Expected Vencord settings with a plugins object');
  const entries = Object.entries(data.plugins);
  if (entries.length > 5000) throw new Error('Too many plugin entries');
  const rows = entries.map(([name, options]) => {
    if (!/^[A-Za-z0-9_-]{1,100}$/.test(name) || !record(options) || typeof options.enabled !== 'boolean') throw new Error('Invalid plugin entry');
    const enabled = options.enabled;
    let status = 'unmapped', target = null, note = 'No verified native counterpart.';
    if (infrastructure.has(name)) { status = 'infrastructure'; note = 'Vencord-specific internal component; do not migrate.'; }
    else if (review.has(name)) { status = 'review-required'; note = 'Not implemented or recommended for automatic migration.'; }
    else if (partial.has(name)) { status = 'partial'; [target, note] = partial.get(name); }
    else if (catalog.has(name)) { status = 'upstream-candidate'; target = catalog.get(name); note = 'Directory verified; feature parity and live compatibility untested.'; }
    if (name === 'SilentTyping' && enabled && options.isEnabled === false) note += ' Suppression is currently off; keep it off unless explicitly requested.';
    return {name, enabled, status, target, note};
  }).sort((a,b) => a.name.localeCompare(b.name, 'en'));
  return {schemaVersion: 1, total: rows.length, enabled: rows.filter(x => x.enabled).length, disabled: rows.filter(x => !x.enabled).length, rows};
}
