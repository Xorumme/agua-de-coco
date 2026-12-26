import { icons } from './controls'
import { parents } from './pages/settings/sections'
import { state } from './state'
import type { SettingsTab, Tab } from './types'

/** One entry of the side menu: a page, or a section of the settings page. */
export type Place = { id: string; label: string; icon: string; tab: Tab; section?: SettingsTab }

export const places: Place[] = [
  { id: 'Play', label: 'Home page', icon: icons.home, tab: 'Play' },
  { id: 'graphics', label: 'Graphics', icon: icons.image, tab: 'Settings', section: 'graphics' },
  { id: 'display', label: 'Display and HDR', icon: icons.display, tab: 'Settings', section: 'display' },
  { id: 'controls', label: 'Controls', icon: icons.gamepad, tab: 'Settings', section: 'controls' },
  { id: 'game', label: 'Game', icon: icons.flag, tab: 'Settings', section: 'game' },
  { id: 'Saves', label: 'Saves', icon: icons.save, tab: 'Saves' },
  { id: 'Mods', label: 'Mods', icon: icons.mods, tab: 'Mods' },
  { id: 'System', label: 'System', icon: icons.setup, tab: 'System' },
  { id: 'launcher', label: 'Launcher', icon: icons.palette, tab: 'Settings', section: 'launcher' },
  { id: 'advanced', label: 'Advanced', icon: icons.settings, tab: 'Settings', section: 'advanced' },
]

/** Settings sections keep the ids their counters and labels already use. */
export function placeId({ id, section }: Place): string {
  return (section ? 'category-' : 'tab-') + id
}

export function currentPlace(): Place {
  const id = state.tab === 'Settings' ? parents[state.settingsTab] ?? state.settingsTab
    : state.tab === 'Logs' || state.tab === 'Benchmark' ? 'System' : state.tab
  return places.find(place => place.id === id) ?? places[0]
}

/** A search lists every section at once, so none of them is the current one. */
export function filteringSettings(): boolean {
  return state.tab === 'Settings' && (!!state.search.trim() || state.changedOnly)
}
