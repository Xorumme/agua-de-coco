import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { runInNewContext } from 'node:vm'
import ts from 'typescript'
import { launcherScript, statements } from './launcher-source.mjs'
import {
  PALETTE_PRESETS, THEME_TOKENS, buildThemeForPreset, detectActivePreset, getPreset,
  hasCustomTokenOverrides, hourOf, resolveEffectiveTokens,
} from '../src/palette.ts'

const css = file => readFileSync(new URL('../src/' + file, import.meta.url), 'utf8')
const rgb = hex => hex.match(/[a-f0-9]{2}/gi).map(pair => parseInt(pair, 16) / 255)

function luminance(rgb) {
  const [r, g, b] = rgb.map(c => c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4)
  return 0.2126 * r + 0.7152 * g + 0.0722 * b
}

function readable(label, foreground, background, least = 4.5) {
  const a = luminance(foreground)
  const b = luminance(background)
  const contrast = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05)
  assert.ok(contrast >= least, label + ' contrast ' + contrast.toFixed(2))
}

test('Rio is the theme, Nordeste the other one, and both have an afternoon and a night', () => {
  assert.deepEqual(PALETTE_PRESETS.map(({ id }) => id), ['rio', 'nordeste'])
  for (const { id, tokens } of PALETTE_PRESETS) {
    const theme = buildThemeForPreset(id)
    assert.deepEqual(theme, { preset: id, colors: {} })
    assert.equal(detectActivePreset(theme), id)
    assert.equal(hasCustomTokenOverrides(theme), false)
    for (const hour of ['day', 'night']) {
      assert.deepEqual(Object.keys(tokens[hour]).sort(), THEME_TOKENS.map(({ key }) => key).sort())
      assert.deepEqual(resolveEffectiveTokens(theme, hour), tokens[hour])
    }
  }
  for (const [hour, expected] of [[0, 'night'], [5, 'night'], [6, 'day'], [17, 'day'], [18, 'night'], [23, 'night']]) {
    assert.equal(hourOf(new Date(2026, 11, 28, hour, 59)), expected, hour + ' h')
  }
})

test('a theme of an older version opens as Rio and own colours stay on top at any hour', () => {
  assert.equal(detectActivePreset({ preset: 'praia', colors: {} }), 'rio')
  assert.equal(getPreset('obsidian').id, 'rio')
  const own = { preset: 'nordeste', colors: { accent: '#123456', fg: 'red' } }
  assert.equal(hasCustomTokenOverrides(own), true)
  for (const hour of ['day', 'night']) {
    assert.deepEqual(resolveEffectiveTokens(own, hour), { ...getPreset('nordeste').tokens[hour], accent: '#123456' })
  }
})

test('text stays readable on every surface of the pages', () => {
  for (const { id, tokens } of PALETTE_PRESETS) for (const hour of ['day', 'night']) {
    const color = key => rgb(tokens[hour][key]), name = id + ' ' + hour + ' '
    readable(name + 'accent text', color('accent-fg'), color('accent'))
    for (const surface of ['bg', 'bg-elevated', 'surface', 'surface-hover']) {
      for (const text of ['fg', 'fg-muted']) readable(name + text + ' on ' + surface, color(text), color(surface))
    }
    for (const surface of ['bg', 'bg-elevated', 'surface']) {
      for (const text of ['ok', 'warn', 'danger', 'accent']) readable(name + text + ' on ' + surface, color(text), color(surface))
    }
  }
})

test('the words of the home page stay readable on the button, the bar and the menu', () => {
  const shell = css('shell.css')
  const blocks = [':root {', ":root[data-theme='rio'][data-hour='night'] {", ":root[data-theme='nordeste'][data-hour='day'] {",
    ":root[data-theme='nordeste'][data-hour='night'] {"]
  for (const block of blocks) {
    const rules = shell.split(block)[1].split('}')[0]
    const color = key => rgb(rules.match(new RegExp('--' + key + ': (#[0-9a-f]{6})'))[1])
    // Forty pixels and bold: large text.
    readable(block + ' play', color('play-ink'), color('play'), 3)
    readable(block + ' menu', color('over'), color('ink'))
    for (const key of ['bar-ink', 'bar-dim', 'gold']) readable(block + ' ' + key, color(key), color('bar'))
  }
})

test('theme readout sees the new pressed chip on each transition to and from Custom', () => {
  const handler = statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === 'updatePaletteTrigger')
  const chips = ['rio', 'nordeste'].map(preset => ({
    dataset: { preset }, pressed: preset === 'rio',
    setAttribute(name, value) { assert.equal(name, 'aria-pressed'); this.pressed = value === 'true' },
  }))
  const captions = []
  const app = {
    config: { theme: { preset: 'rio', custom: true } },
    detectActivePreset: theme => theme.preset, hasCustomTokenOverrides: theme => theme.custom,
    getPreset() {}, resolveEffectiveTokens() {}, el() {}, document: { querySelectorAll: () => chips },
    syncSettingsCounts() { captions.push(chips.find(chip => chip.pressed)?.dataset.preset ?? 'Custom') },
  }
  runInNewContext(launcherScript(handler.getText()), app)
  app.updatePaletteTrigger()
  app.config.theme = { preset: 'nordeste', custom: false }
  app.updatePaletteTrigger()
  assert.deepEqual(captions, ['Custom', 'nordeste'])
})
