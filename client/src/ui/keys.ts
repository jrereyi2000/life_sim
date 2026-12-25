/** What the keys do. People may put every one of them elsewhere (settings.keys: action -> key code). */
export const ACTIONS: [string, string, string][] = [
  ['forward', 'KeyW', 'Move the view forward'], ['backward', 'KeyS', 'Move back'], ['left', 'KeyA', 'Move left'], ['right', 'KeyD', 'Move right'], ['turnleft', 'KeyQ', 'Turn left'], ['turnright', 'KeyE', 'Turn right'],
  ['pause', 'Space', 'Pause'], ['speed1', 'Digit1', 'Normal speed'], ['speed2', 'Digit2', 'Fast'], ['speed3', 'Digit3', 'Very fast'], ['next', 'Tab', 'Next person'], ['follow', 'KeyF', 'Follow the person'], ['face', 'KeyV', 'Close to the face, or to two who talk'], ['notebook', 'KeyN', 'Notebook'],
  ['up', 'PageUp', 'Up a floor'], ['down', 'PageDown', 'Down a floor'], ['walls', 'Home', 'Walls'], ['roof', 'KeyR', 'Roof; turn a thing while building'], ['build', 'KeyB', 'Build and buy'], ['homes', 'KeyH', 'Households'], ['phone', 'KeyP', 'Telephone'], ['town', 'KeyM', 'Map of the town'], ['life', 'KeyO', 'The book of a life'], ['sound', 'KeyK', 'Sound on, off'], ['log', 'KeyL', 'Everything said and done'], ['numbers', 'F3', 'Drawing numbers'],
];
const DEFAULT = new Map(ACTIONS.map(a => [a[0], a[1]])); let own: Record<string, string> = {}, back = new Map<string, string>();
export function setKeys(k: Record<string, string> = {}) { own = k; back = new Map(ACTIONS.map(([a]) => [codeOf(a), a])); }
export const codeOf = (action: string) => own[action] ?? DEFAULT.get(action) ?? '';
export const actionOf = (code: string) => back.get(code);
export const keyName = (code: string) => code.replace(/^(Key|Digit)/, '').replace('Numpad', 'Num ').replace(/([a-z])([A-Z])/g, '$1 $2');
/** Puts an action on a key; whoever had the key takes the old one in exchange. */
export function rebind(action: string, code: string): Record<string, string> { const was = codeOf(action), other = actionOf(code), k = { ...own, [action]: code }; if (other && other !== action) k[other] = was; for (const a in k) if (k[a] === DEFAULT.get(a)) delete k[a]; setKeys(k); return k; }
setKeys();
