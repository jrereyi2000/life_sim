import { VOLUMES, type Volumes } from '../audio/sound';
export interface Settings { sound: Volumes; quality: 'low' | 'high' | 'ultra'; uiScale: number; reducedMotion: boolean; edgeTurn: boolean; tutorial: number; autosave: boolean; hurry: boolean; safeColours: boolean; keys: Record<string, string> }
const KEY = 'alderwick.settings';
export function loadSettings(): Settings {
  const d: Settings = { sound: { ...VOLUMES }, quality: 'high', uiScale: 1, reducedMotion: matchMedia('(prefers-reduced-motion: reduce)').matches, edgeTurn: false, tutorial: 0, autosave: true, hurry: true, safeColours: false, keys: {} };
  try { const s = JSON.parse(localStorage.getItem(KEY) ?? '{}'); return { ...d, ...s, sound: { ...VOLUMES, ...s.sound } }; } catch { return d; }
}
export function saveSettings(s: Settings) { try { localStorage.setItem(KEY, JSON.stringify(s)); } catch { /* private window */ } }
