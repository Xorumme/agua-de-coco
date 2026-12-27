import { tx } from './render'
import { state } from './state'

const channelKey = 'coco.updateChannel'

export type UpdateChannel = 'stable' | 'rc'

/** Which releases are offered. Until the player chooses, a release candidate keeps getting candidates. */
function updateChannel(): UpdateChannel {
  let saved: string | null = null
  try { saved = localStorage.getItem(channelKey) } catch { /* the default below */ }
  return saved === 'stable' || saved === 'rc' ? saved : state.boot.appVersion?.includes('-') ? 'rc' : 'stable'
}

function saveUpdateChannel(channel: UpdateChannel): void {
  try { localStorage.setItem(channelKey, channel) } catch { /* the default applies */ }
}

/** The two update choices, for the launcher's Version page. */
function channelChoice(): string {
  const current = updateChannel()
  const option = (channel: UpdateChannel, label: string) =>
    `<button type="button" class="seg-btn" role="radio" id="update-channel-${channel}" data-action="update-channel" data-channel="${channel}"
      aria-checked="${current === channel}">${tx(label)}</button>`
  return `<div class="setting-row">
      <span class="setting-label">${tx('Automatic updates')}</span>
      <div class="segmented" role="radiogroup" aria-label="${tx('Automatic updates')}">
        ${option('stable', 'Stable versions only')}${option('rc', 'Stable and release candidates (RC)')}
      </div>
    </div>
    <p class="setting-desc">${tx('Checked when the launcher opens. You are told about the new version and install it with one click; settings, saves and shader cache are kept.')}</p>`
}

export { channelChoice, saveUpdateChannel, updateChannel }
