import { horizon, SCENE_HEIGHT, SCENE_WIDTH } from './scene'
import { detectActivePreset } from './palette'
import { state } from './state'

// An old television being turned on: a dot, a line along the horizon, then the picture opens from it. Once, when
// the launcher starts. The steps are in boot-splash.css (the light) and shell.css (what it reveals).
const SCREEN = 1900
const SCENE = 4900

let played = false

/** Where the sea meets the sky on the screen, whatever the window's size. */
function seaLine(): number {
  const box = document.getElementById('scene')?.getBoundingClientRect()
  if (!box?.height || !state.config) return window.innerHeight * 0.62
  const scale = Math.max(box.width / SCENE_WIDTH, box.height / SCENE_HEIGHT)
  return box.bottom - (SCENE_HEIGHT - horizon[detectActivePreset(state.config.theme)]) * scale
}

export function playOpening(): void {
  const splash = document.getElementById('boot-splash')
  const app = document.getElementById('app')
  if (!splash || !app || played) return
  played = true
  if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
    splash.remove()
    return
  }
  const timers: number[] = []
  const end = () => {
    timers.forEach(clearTimeout)
    splash.remove()
    app.classList.remove('opening', 'opening-screen')
    document.removeEventListener('pointerdown', end, true)
    document.removeEventListener('keydown', end, true)
  }
  const begin = () => {
    document.documentElement.style.setProperty('--sea', Math.round(seaLine()) + 'px')
    splash.classList.add('on')
    app.classList.add('opening', 'opening-screen')
    timers.push(window.setTimeout(() => {
      splash.remove()
      app.classList.remove('opening-screen')
    }, SCREEN), window.setTimeout(end, SCENE))
    document.addEventListener('pointerdown', end, true)
    document.addEventListener('keydown', end, true)
  }
  if (document.visibilityState !== 'hidden') requestAnimationFrame(begin)
  else document.addEventListener('visibilitychange', () => requestAnimationFrame(begin), { once: true })
}
