/**
 * Thème clair ou sombre. Le choix vit dans localStorage ; sans choix, le thème du système.
 * app.html pose `data-theme` avant le premier rendu (pas de flash) avec la même règle.
 */
export type Theme = 'light' | 'dark';

const KEY = 'mcinfo-theme';

export function currentTheme(): Theme {
  return document.documentElement.dataset.theme === 'light' ? 'light' : 'dark';
}

export function setTheme(theme: Theme): void {
  document.documentElement.dataset.theme = theme;
  try {
    localStorage.setItem(KEY, theme);
  } catch {
    // Stockage refusé (navigation privée) : le choix vaut pour la page ouverte.
  }
  document.querySelector('meta[name="theme-color"]')?.setAttribute('content', theme === 'light' ? '#e3e5e9' : '#1b1c21');
}
