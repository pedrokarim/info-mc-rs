// Exécuté dans Brave, sur https://namemc.com/capes, par `evaluate_script` (sourcePath + filePath).
// NameMC est derrière Cloudflare : un fetch depuis le terminal reçoit un 403, d'où le passage
// par le navigateur. Les textures viennent de s.namemc.com/i/<id>.js, un JSONP qui appelle
// `nmci({ id: base64 })` : une balise <script> le charge sans blocage CORS.
async () => {
  const cards = [...document.querySelectorAll('main a[href^="/cape/"]')];
  if (cards.length === 0) {
    throw new Error('Aucune cape trouvée : la page n’est pas https://namemc.com/capes, ou Cloudflare demande une vérification.');
  }

  const capes = cards.map((a) => ({
    namemcId: a.getAttribute('href').split('/').pop(),
    name: a.querySelector('.card-header').innerText.trim().replace(/[’‘]/g, "'"),
    users: Number(a.querySelector('.position-absolute').innerText.replace(/\D/g, '')),
  }));

  const textures = {};
  const previous = window.nmci;
  window.nmci = (payload) => Object.assign(textures, payload);
  try {
    await Promise.all(
      capes.map(
        ({ namemcId }) =>
          new Promise((resolve) => {
            const script = document.createElement('script');
            script.src = `https://s.namemc.com/i/${namemcId}.js?t=${Date.now()}`;
            script.onload = script.onerror = () => {
              script.remove();
              resolve();
            };
            document.head.appendChild(script);
          }),
      ),
    );
  } finally {
    window.nmci = previous;
  }

  return {
    source: location.href,
    fetchedAt: new Date().toISOString(),
    capes: capes.map((cape) => ({ ...cape, texture: textures[cape.namemcId] ?? null })),
  };
}
