import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { registerHooks } from 'node:module'
import test from 'node:test'
registerHooks({
  resolve(specifier, context, next) {
    return next(specifier.startsWith('.') && !specifier.endsWith('.ts') ? specifier + '.ts' : specifier, context)
  },
})
const { groups, reachesEngine020 } = await import('../src/pages/settings/sections.ts')

test('Only what the engine of 0.2.0 takes is offered, and the launcher\'s own rows stay', () => {
  for (const key of ['neural_rendering_scale', 'hdr_paper_white', 'upscaler_mode', 'motion_blur']) {
    assert.ok(reachesEngine020('graphics', key), key)
  }
  for (const key of ['color_filter', 'texture_sharpness', 'crowd_density', 'hdr_brightness', 'perf_alerts', 'frame_warp']) {
    assert.ok(!reachesEngine020('graphics', key), key)
  }
  for (const [, keys] of groups.launcher) for (const key of keys) assert.ok(reachesEngine020('launcher', key), key)
  assert.ok(reachesEngine020('experimental', 'bvh_quality'))
})

test('The note about F10 is in Portuguese too', () => {
  const pt = readFileSync(new URL('../src/locales/pt-BR.ts', import.meta.url), 'utf8')
  assert.match(pt, /"More settings are in the game: press F10\.": "/)
})
