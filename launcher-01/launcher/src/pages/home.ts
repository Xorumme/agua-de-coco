import { invoke } from '@tauri-apps/api/core'
import { achievementsButton, refreshAchievements } from '../achievements'
import { activityText } from '../actionbar'
import { icons, defaultUpscalerMode } from '../controls'
import { t } from '../i18n'
import { drawings } from '../places'
import { displayChoice, el, formatChoiceLabel, isNvidiaGpu, selectedRuntimes, settingValue, tx } from '../render'
import { state } from '../state'
import { type Page, views } from '../views'
import { firstRunPlayHint, firstRunReady, renderFirstRunSetup, updateFirstRunActions } from './first-run'
import { gameFileWarning, playHeading, textureFact } from './play'

function renderHome(): string {
  if (state.firstRunPending) return renderFirstRunSetup()
  return `<div class="home">
    <h1 id="home-title" class="spoken-value"></h1>
    <button type="button" class="home-play" id="hero-play" data-action="hero-play" disabled>${drawings.play}<span>${tx('Play')}</span></button>
    <button type="button" class="home-status" id="home-status" data-action="home-status" title="${tx('Show details')}">
      <span id="home-status-mark"></span><span id="home-status-text"></span>
    </button>
    <button type="button" class="home-prepare" id="hero-prepare" data-action="prepare-play"
      title="${tx(state.boot.platform?.engine020 ? 'Play already prepares everything while the game opens.' : 'Prepares the shaders first, so the game stutters less. The first time takes a while.')}">${tx('Prepare & play')}</button>
  </div>`
}

/** The strip under the picture: what the picture is made with, each a way to its setting, and the achievements. */
export function homeBar(): string {
  const item = (key: string, label: string) => `<button type="button" data-use="${key}">
    <small>${tx(label)}</small><b id="home-${key}"></b></button>`
  return `<footer class="home-bar" aria-label="${tx('Summary')}">
    <div class="home-facts">${item('upscaler_mode', 'Image')}${item('neural_rendering', 'DLSS 5')}${
      item('frame_generation', 'Frame Gen')}${item('hdr', 'HDR')}</div>
    ${achievementsButton()}
  </footer>`
}

function summary(): Record<string, string> {
  const upscaler = settingValue('upscaler')
  const provider = upscaler === 'default' ? (isNvidiaGpu() ? 'dlss' : 'off') : upscaler
  const mode = displayChoice('upscaler_mode')
  const onOff = (key: string) => t(settingValue(key) === 'on' ? 'Turned on' : 'Turned off')
  const neural = settingValue('neural_rendering_scale')
  const frames = settingValue('frame_generation')
  return {
    upscaler_mode: provider === 'off' ? 'TAAU'
      : formatChoiceLabel(provider) + ' ' + formatChoiceLabel(mode === 'default' ? defaultUpscalerMode(state.config.launch.console) : mode),
    neural_rendering: settingValue('neural_rendering') === 'on' ? (neural === 'default' ? '50%' : neural) : t('Turned off'),
    frame_generation: ['default', 'off'].includes(frames) ? t('Turned off') : formatChoiceLabel(frames),
    hdr: onOff('hdr'),
  }
}

export function updateHomeBar(): void {
  if (!el('home-hdr')) return
  for (const [key, value] of Object.entries(summary())) el('home-' + key)!.textContent = state.settingsLoaded ? value : '—'
}

let played = ''

async function refreshHours(): Promise<void> {
  const seconds = await invoke<number | null>('playtime_seconds').catch(() => null)
  const minutes = Math.floor((seconds ?? 0) / 60)
  played = minutes >= 60 ? t('{0} h played', Math.floor(minutes / 60)) : minutes ? t('{0} min played', minutes) : ''
  updateHomeStatus()
}

function status(): ['ok' | 'warn' | 'busy', string] {
  const activity = activityText()
  if (activity) return ['busy', activity]
  if (!firstRunReady()) return ['warn', firstRunPlayHint()]
  if (state.process?.crash) return ['warn', t('The game closed unexpectedly')]
  const files = gameFileWarning()
  if (files) return ['warn', files]
  const textures = textureFact()
  if (textures && textures[0] !== 'ok') return ['warn', textures[1] + ' · ' + textures[2]]
  if (state.runtimesChecked && selectedRuntimes().pending.length) return ['warn', t('Runtimes') + ' · ' + t('Fix needed')]
  return ['ok', [t('All ready'), played].filter(Boolean).join(' · ')]
}

export function updateHomeStatus(): void {
  const text = el('home-status-text')
  if (!text) return
  const [tone, message] = status()
  if (text.textContent !== message) text.textContent = message
  const mark = el('home-status-mark')!
  if (mark.dataset.tone === tone) return
  mark.dataset.tone = tone
  mark.innerHTML = tone === 'ok' ? drawings.ready : tone === 'warn' ? icons.warn : icons.clock
}

/** Settings that reached the launcher while the home page or the settings are open. */
export function updateQuickGraphics(): void {
  if (state.tab === 'Settings') views.drawSettingsTabContent()
  else views.updateChrome()
}

export function refreshHome(): void {
  if (state.tab !== 'Play' || state.firstRunPending) return
  void refreshHours()
  void refreshAchievements()
}

export const homePage: Page = {
  render: renderHome,
  restoreFocus: true,
  mounted: refreshHome,
  update() {
    if (state.firstRunPending) return updateFirstRunActions()
    const heading = el('home-title')
    if (!heading) return
    heading.textContent = playHeading()[0]
    updateHomeStatus()
    updateHomeBar()
  },
}
