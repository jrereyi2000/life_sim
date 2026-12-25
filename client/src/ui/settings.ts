export interface Settings { quality: 'low' | 'high' | 'ultra'; uiScale: number; reducedMotion: boolean; edgeTurn: boolean; tutorial: number; autosave: boolean }
const KEY = 'alderwick.settings';
export function loadSettings(): Settings {
  const d: Settings = { quality: 'high', uiScale: 1, reducedMotion: matchMedia('(prefers-reduced-motion: reduce)').matches, edgeTurn: false, tutorial: 0, autosave: true };
  try { return { ...d, ...JSON.parse(localStorage.getItem(KEY) ?? '{}') }; } catch { return d; }
}
export function saveSettings(s: Settings) { try { localStorage.setItem(KEY, JSON.stringify(s)); } catch { /* private window */ } }
