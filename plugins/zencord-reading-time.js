// @description Local reading-time label for long messages.
// @version 0.1.1
// @author ZenCord contributors
// @enabled false
// @platform desktop
(function () {
  if (typeof phoenix.ui?.addMessageAccessory !== 'function') return;
  const settings = phoenix.settings.define({
    minimumWords: {type:'number',title:'Minimum words',default:120},
    wordsPerMinute: {type:'number',title:'Words per minute',default:220}
  });
  const clamp = (v, fallback, min, max) => Number.isFinite(v) ? Math.min(max, Math.max(min, Math.round(v))) : fallback;
  phoenix.ui.addMessageAccessory({placement:'content',render(ctx) {
    const message = ctx.message;
    if (!message || typeof message.content !== 'string' || message.author?.bot) return null;
    const content = message.content.trim();
    if (!content) return null;
    const words = content.split(/\s+/).length;
    if (words < clamp(settings.minimumWords,120,20,5000)) return null;
    return 'ZenCord: ~' + Math.ceil(words / clamp(settings.wordsPerMinute,220,60,1000)) + ' min read';
  }});
})();
