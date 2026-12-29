import { invoke } from '@tauri-apps/api/core'
import { achievementList } from './achievements-list'
import { getLanguage, t } from './i18n'
import { drawings } from './places'
import { el, tx } from './render'
import { state } from './state'
import { esc } from './ui'

/** What the game has written about an achievement. One it has not touched yet is not listed. */
interface Progress { id: number; percent: number; unlockedAt: number | null }

let progress: Progress[] = []

export type Achievement = { id: number; title: string; about: string; secret: boolean; percent: number; unlockedAt: number | null }

/** Unlocked first, the latest on top, then what is nearest to being done. A secret one stays secret until it is. */
export function achievements(known: readonly Progress[], language: string): Achievement[] {
  const byId = new Map(known.map(item => [item.id, item]))
  const own = language === 'pt-BR'
  return achievementList.map(([id, secret, title, about, titulo, sobre], index) => {
    const item = byId.get(id)
    const percent = Math.max(0, Math.min(100, item?.percent ?? 0))
    const unlockedAt = percent === 100 ? item?.unlockedAt ?? null : null
    return { id, index, title: own ? titulo : title, about: own ? sobre : about, secret: secret && percent < 100, percent, unlockedAt }
  }).sort((a, b) => b.percent - a.percent || (b.unlockedAt ?? 0) - (a.unlockedAt ?? 0) || Number(a.secret) - Number(b.secret) || a.index - b.index)
}

function drawAchievements(): void {
  const all = achievements(progress, getLanguage())
  const done = all.filter(item => item.percent === 100)
  const last = done.find(item => item.unlockedAt)
  const count = el('achievements-count')
  if (!count) return
  count.textContent = t('{0} of {1} achievements', done.length, all.length)
  const latest = el('achievements-last')!
  latest.textContent = last ? t('Latest: {0}', last.title) : done.length ? t('See the list') : t('None unlocked yet')
  el('achievements-fill')!.style.width = done.length * 100 / all.length + '%'
}

export async function refreshAchievements(): Promise<void> {
  drawAchievements()
  progress = await invoke<Progress[]>('achievements', { dataDir: state.config.paths.dataDir }).catch(() => progress)
  drawAchievements()
}

export function achievementsButton(): string {
  return `<button type="button" class="trophies" data-action="achievements" aria-haspopup="dialog">
    <span class="trophy">${drawings.trophy}</span>
    <b id="achievements-count"></b>
    <small><span id="achievements-last"></span><span class="more" aria-hidden="true">›</span></small>
    <span class="trophy-track" aria-hidden="true"><i id="achievements-fill"></i></span>
  </button>`
}

function row(item: Achievement): string {
  const done = item.percent === 100
  const note = done
    ? item.unlockedAt ? new Date(item.unlockedAt * 1000).toLocaleDateString(getLanguage()) : ''
    : item.percent ? item.percent + '%' : ''
  return `<li class="${done ? 'done' : ''}">
    <span class="trophy">${done ? drawings.ready : drawings.trophy}</span>
    <div><h3>${item.secret ? tx('Secret achievement') : esc(item.title)}</h3>
      <p>${item.secret ? tx('Keep playing to reveal it.') : esc(item.about)}</p>
      ${!done && item.percent ? `<span class="trophy-track" aria-hidden="true"><i style="width:${item.percent}%"></i></span>` : ''}</div>
    <small>${esc(note)}</small>
  </li>`
}

export async function showAchievements(): Promise<void> {
  await refreshAchievements()
  if (document.querySelector('.trophy-list')) return
  const all = achievements(progress, getLanguage())
  const dialog = document.createElement('dialog')
  dialog.className = 'trophy-list'
  dialog.setAttribute('aria-labelledby', 'trophy-heading')
  dialog.innerHTML = `
    <header><h2 id="trophy-heading">${tx('Achievements')}</h2>
      <span>${esc(t('{0} of {1}', all.filter(item => item.percent === 100).length, all.length))}</span>
      <form method="dialog"><button class="btn sm" autofocus>${tx('Close')}</button></form></header>
    <ul tabindex="0">${all.map(row).join('')}</ul>`
  dialog.onclick = event => { if (event.target === dialog) dialog.close() }
  dialog.onclose = () => dialog.remove()
  document.body.append(dialog)
  dialog.showModal()
}
