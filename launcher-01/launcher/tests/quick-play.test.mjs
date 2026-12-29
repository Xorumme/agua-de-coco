import assert from 'node:assert/strict'
import test from 'node:test'
import { Script } from 'node:vm'
import ts from 'typescript'
import { launcherScript, modules, statements } from './launcher-source.mjs'

const names = ['main', 'listenForProcessStatus', 'handleProcessStatus', 'showProcessResult', 'refineFailureNotice']
const handlers = statements.filter(node => ts.isFunctionDeclaration(node) && names.includes(node.name?.text))
assert.equal(handlers.length, names.length)
const script = new Script(launcherScript(handlers.map(node => node.getText().replace(/^export /, '')).join('\n')),
  { filename: 'launcher:quick-play' })

async function open(startupStatus, duringLoad = []) {
  const listeners = new Map(), notices = [], chrome = []
  let mounted = false
  const state = {
    app: {}, installDropdowns() {},
    async listen(name, handler) { listeners.set(name, handler) },
    async invoke(name) {
      if (name === 'adopt_game_settings') return
      assert.equal(name, 'bootstrap')
      assert.ok(listeners.has('process-status'))
      return { config: { paths: {} }, definitions: [], configPath: 'private-config-path', startupStatus }
    },
    async setLanguage() {
      for (const payload of duringLoad) listeners.get('process-status')({ payload })
    },
    tab: 'Play', telemetry: {}, window: { addEventListener() {}, setTimeout() {}, setInterval() {} },
    mountShell() {}, playOpening() {}, followClock() {}, buildThemeForPreset: preset => ({ preset, colors: {} }), wireEvents() {}, applyThemeToDocument() {}, applyUiScale() {},
    renderPane() { mounted = true }, syncWindowMaxState() {}, drawUpdateUi() {},
    async refreshReady() {}, skipFinishedSetup() {}, refreshSettings() {}, refreshBindings() {}, refreshHome() {}, refreshSetup() {},
    async detectHardware() {}, resetLiveMetrics() {},
    setNotice(text, error, actions) { notices.push({ text, error, actions }) },
    updateChrome() {
      assert.ok(mounted && listeners.has('update-progress'))
      chrome.push(state.process)
    },
  }
  script.runInNewContext(state)
  await state.main()
  return { chrome, notices, send: payload => listeners.get('process-status')({ payload }) }
}

const running = { kind: 'play', active: true, failed: false, message: 'Game running' }
const failure = { kind: 'play', active: false, failed: true, message: 'original error', startupError: 'agility', crash: null }

test('quick play restores the same recovery actions as a live exit without appending configPath', async () => {
  const { chrome, notices, send } = await open(failure)
  assert.deepEqual(chrome, [failure])
  assert.equal(notices[0].actions[0].action, 'notice-open-runtimes')
  assert.ok(!notices[0].text.includes('private-config-path'))
  send(failure)
  assert.equal(notices.length, 2)
  assert.equal(notices[0].text, notices[1].text)
  const crash = { ...failure, crash: { id: 'crash-1' } }
  const result = await open(crash)
  assert.equal(result.chrome[0].crash, crash.crash)
})

test('an exit during UI startup wins over an active snapshot, with no dropped or duplicate events', async () => {
  const { chrome, notices, send } = await open(running, [running, failure])
  assert.deepEqual(chrome, [running, failure])
  assert.equal(notices.length, 1)
  send(running)
  assert.deepEqual(chrome, [running, failure, running])
  assert.deepEqual((await open(failure, [failure])).chrome, [failure])
  assert.deepEqual((await open(null)).chrome, [])
})

test('the opening plays once, ends on a click or a key, and is skipped with reduced motion', () => {
  const own = modules.find(file => file.fileName === 'opening.ts').statements.filter(node => !ts.isImportDeclaration(node))
  const source = new Script(launcherScript(own.map(node => node.getText().replace(/^export /, '')).join('\n')))
  function opening(reduced = false, visibilityState = 'visible') {
    const classes = new Set(), events = {}, timers = new Map(), splash = { on: 0, removed: 0 }
    const app = {
      state: {}, requestAnimationFrame: cb => cb(), clearTimeout: id => timers.delete(id),
      window: { innerHeight: 800, matchMedia: () => ({ matches: reduced }), setTimeout: (cb, delay) => (timers.set(delay, cb), delay) },
      document: {
        visibilityState, documentElement: { style: { setProperty() {} } },
        getElementById: id => id === 'app' ? { classList: { add: (...names) => names.forEach(name => classes.add(name)), remove: (...names) => names.forEach(name => classes.delete(name)) } }
          : id === 'boot-splash' ? { classList: { add() { splash.on++ } }, remove() { splash.removed++ } } : null,
        addEventListener(type, handler) { events[type] = handler },
        removeEventListener(type, handler) { if (events[type] === handler) delete events[type] },
      },
    }
    source.runInNewContext(app)
    app.playOpening()
    return { app, classes, events, timers, splash }
  }
  for (const type of ['pointerdown', 'keydown']) {
    const s = opening()
    assert.deepEqual([...s.classes], ['opening', 'opening-screen'])
    s.events[type]()
    assert.equal(s.classes.size + s.timers.size + Object.keys(s.events).length, 0)
    s.app.playOpening()
    assert.equal(s.splash.on, 1)
  }
  const whole = opening()
  for (const delay of [...whole.timers.keys()].sort((a, b) => a - b)) whole.timers.get(delay)()
  assert.equal(whole.classes.size, 0)
  const still = opening(true)
  assert.equal(still.splash.on, 0)
  assert.equal(still.splash.removed, 1)
  assert.equal(still.classes.size, 0)
  const hidden = opening(false, 'hidden')
  assert.equal(hidden.splash.on, 0)
  hidden.events.visibilitychange()
  assert.equal(hidden.splash.on, 1)
})
