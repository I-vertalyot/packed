/* Packed inside Tauri: small fixes for things a plain browser does by itself.
   Loaded only in the app (prepare-web.mjs adds it); does nothing in a browser. */
(function () {
  var T = window.__TAURI__;
  if (!T) return;

  /* no service worker in the app: the files ship inside it */
  try { delete Navigator.prototype.serviceWorker; } catch (e) {}

  /* outside links (Instagram, Buy me a coffee, WhatsApp, e-mail…) open in the system browser/app */
  function isOutside(href) {
    return /^(https?:|mailto:|tel:)/i.test(href) && href.indexOf(location.origin) !== 0;
  }
  function openOutside(href) {
    try { T.opener.openUrl(href); } catch (e) { console.error(e); }
  }
  document.addEventListener('click', function (e) {
    var a = e.target && e.target.closest ? e.target.closest('a[href]') : null;
    if (!a || a.hasAttribute('download')) return;
    if (isOutside(a.href)) { e.preventDefault(); e.stopPropagation(); openOutside(a.href); }
  }, true);
  var winOpen = window.open;
  window.open = function (u) {
    var href = u ? new URL(u, location.href).href : '';
    if (href && isOutside(href)) { openOutside(href); return null; }
    return winOpen.apply(window, arguments);
  };

  /* downloads (PDF, inventory export, backup): ask where to save, then write the file */
  var nativeClick = HTMLAnchorElement.prototype.click;
  HTMLAnchorElement.prototype.click = function () {
    if (this.hasAttribute('download') && /^(blob:|data:)/.test(this.href)) {
      saveAs(this.href, this.getAttribute('download') || 'packed-file');
      return;
    }
    return nativeClick.call(this);
  };
  async function saveAs(href, name) {
    try {
      var bytes = new Uint8Array(await (await fetch(href)).arrayBuffer());
      var ext = (name.split('.').pop() || '').toLowerCase();
      var path = await T.dialog.save({
        defaultPath: name,
        filters: ext ? [{ name: ext.toUpperCase(), extensions: [ext] }] : []
      });
      if (!path) return;
      await T.fs.writeFile(path, bytes);
    } catch (e) { console.error('save failed', e); }
  }
})();
