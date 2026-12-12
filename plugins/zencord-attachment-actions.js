// @description Open a single visible Discord attachment in your browser.
// @version 0.1.0
// @author ZenCord contributors
// @enabled false
// @platform desktop
(function () {
  const ui = phoenix.ui;
  if (typeof ui?.addMessageAction !== 'function' || typeof ui.openUrl !== 'function') return;
  function attachmentUrl(ctx) {
    const attachments = ctx.message?.attachments;
    if (!Array.isArray(attachments) || attachments.length !== 1) return null;
    const item = attachments[0];
    if (!item || item.ephemeral || item.is_spoiler || typeof item.filename !== 'string' || item.filename.startsWith('SPOILER_')) return null;
    const url = item.url;
    if (typeof url !== 'string' || url.length > 4096 || !/^https:\/\/(?:cdn\.discordapp\.com|media\.discordapp\.net)\/attachments\/[0-9]+\/[0-9]+\/[A-Za-z0-9._%+~!()-]+(?:\?[A-Za-z0-9%_&=.+~:-]*)?$/.test(url)) return null;
    return url;
  }
  ui.addMessageAction({
    label: 'Open attachment in browser',
    visible: ctx => attachmentUrl(ctx) !== null,
    onPress(ctx) {
      const url = attachmentUrl(ctx);
      if (!url) return;
      try { ui.openUrl(url); } catch { ui.toast?.('Could not open attachment'); }
    }
  });
})();
