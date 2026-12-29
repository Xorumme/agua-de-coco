import { state } from './state'
import type { Tab } from './types'

const drawing = (path: string, filled = false) => `<svg viewBox="0 0 24 24" fill="${filled ? 'currentColor' : 'none'}" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="${path}"/></svg>`

export const drawings = {
  play: drawing('M7 4.5v15l12.5-7.5z', true),
  ready: drawing('M5 12.5l4.5 4.5L19 7.5'),
  trophy: drawing('M7 4h10v6a5 5 0 0 1-10 0zM7 6H4c0 3 1 5 3.5 5M17 6h3c0 3-1 5-3.5 5M12 15v4M8 20h8'),
}

/** One entry of the menu at the top. Settings and System have sections of their own below it. */
export type Place = { id: Tab; label: string; icon: string }

export const places: Place[] = [
  { id: 'Play', label: 'Main', icon: drawing('M3 11 12 4l9 7v9h-6v-6H9v6H3z') },
  { id: 'Settings', label: 'Settings', icon: drawing('M4 7h9m5 0h2M4 17h2m5 0h9M15.5 4.5v5M8.5 14.5v5') },
  { id: 'Saves', label: 'Saves', icon: drawing('M5 4h11l3 3v13H5zM8 4v5h7V4M8 20v-6h8v6') },
  { id: 'Mods', label: 'Mods', icon: drawing('M9 4h6v4h5v6h-3v6H4v-6h3v-4h2z') },
  { id: 'System', label: 'System', icon: drawing('M14 6a4 4 0 0 1 5-1l-3 3 1 2 2 1 3-3a4.5 4.5 0 0 1-6 5l-7 7-3-3 7-7a4 4 0 0 1 1-4z') },
]

export function placeId({ id }: Place): string {
  return 'tab-' + id
}

export function currentPlace(): Place {
  const id = state.tab === 'Logs' || state.tab === 'Benchmark' ? 'System' : state.tab
  return places.find(place => place.id === id) ?? places[0]
}

/** A search lists every section at once, so none of them is the current one. */
export function filteringSettings(): boolean {
  return state.tab === 'Settings' && (!!state.search.trim() || state.changedOnly)
}
