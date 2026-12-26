import { icons } from '../controls'
import { el, renderFieldByKey, replaceContent, tx } from '../render'
import { state } from '../state'
import { type Page, views } from '../views'
import { renderFirstRunSetup, updateFirstRunActions } from './first-run'
import { playHeading, updateFactsBar } from './play'
import { refreshPlaytime } from './saves'
import { drawVramCard } from './settings'
import { renderPresetRow } from './settings/presets'
import { prepareRow } from './settings/selector'

// The settings that change the picture the most. The rest is one click away.
const homeKeys = ['upscaler_mode', 'ray_reconstruction', 'neural_rendering', 'frame_generation', 'frame_rate', 'hdr']

function renderHome(): string {
  if (state.firstRunPending) return renderFirstRunSetup()
  return `<div class="home">
    <section class="hero" aria-labelledby="home-title">
      <div class="hero-sea" aria-hidden="true"><i></i><i></i><i></i></div>
      <div class="hero-copy">
        <h1 id="home-title"></h1>
        <p id="home-note"></p>
        <div class="hero-actions">
          <button type="button" class="btn primary" id="hero-play" data-action="hero-play" disabled>${icons.play}<span>${tx('Play')}</span></button>
          <button type="button" class="btn" id="hero-prepare" data-action="prepare-play">${icons.shaders}<span>${tx('Prepare & play')}</span></button>
        </div>
        <p id="total-playtime" class="hero-time" hidden></p>
      </div>
      <img class="hero-coco" src="/brand/coco-512.png" width="512" height="512" alt="" draggable="false">
    </section>
    <div class="home-grid">
      <section class="home-card" aria-labelledby="home-image">
        <header><h2 id="home-image">${tx('Image')}</h2>
          <button type="button" class="btn sm ghost" data-jump-settings="graphics">${tx('All graphics settings')}${icons.arrowRight}</button></header>
        <div id="home-rows"></div>
      </section>
      <div class="home-side">
        <div id="vram-card" hidden></div>
        <section class="home-card" aria-labelledby="home-ready">
          <header><h2 id="home-ready">${tx('Ready to run')}</h2></header>
          <div id="play-facts" hidden></div>
        </section>
      </div>
    </div>
  </div>`
}

function drawHomeRows(): void {
  const host = el('home-rows')
  if (!host) return
  const fragment = document.createElement('template')
  fragment.innerHTML = renderPresetRow() + homeKeys.map(renderFieldByKey).join('')
  for (const row of fragment.content.querySelectorAll<HTMLElement>('.setting-row')) prepareRow(row, row.dataset.rowKey!)
  replaceContent(host, fragment.content)
}

export function updateQuickGraphics(): void {
  if (state.tab === 'Settings') views.drawSettingsTabContent()
  else if (state.tab === 'Play') {
    drawHomeRows()
    drawVramCard()
  }
  views.updateChrome()
}

export const homePage: Page = {
  render: renderHome,
  restoreFocus: true,
  mounted() {
    if (state.firstRunPending) return
    drawHomeRows()
    drawVramCard()
    void refreshPlaytime()
  },
  update() {
    if (state.firstRunPending) return updateFirstRunActions()
    const [title, note] = playHeading()
    const heading = el('home-title')
    if (!heading) return
    heading.textContent = title
    el('home-note')!.textContent = note
    updateFactsBar()
  },
}
