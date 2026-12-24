// Registers the service worker that makes the app work offline.
// {% if include_pwa %}
if ('serviceWorker' in navigator) {
  window.addEventListener('load', () => {
    navigator.serviceWorker.register('/sw.js').catch((err) => console.log('No service worker:', err));
  });
}
// An installed app asks the browser not to clear its data when space runs low.
window.addEventListener('appinstalled', () => navigator.storage?.persist?.());
// {% endif %}
