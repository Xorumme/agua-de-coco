import type { Hour, PresetId, Theme } from './types'

export interface ThemeTokenMeta {
  key: string
  label: string
  group: 'core' | 'detail'
}

type Tokens = Record<string, string>

export interface PalettePreset {
  id: PresetId
  name: string
  tagline: string
  tokens: Record<Hour, Tokens>
}

export const THEME_TOKENS: ThemeTokenMeta[] = [
  { key: 'bg', label: 'Base', group: 'core' },
  { key: 'surface', label: 'Surface', group: 'core' },
  { key: 'fg', label: 'Text', group: 'core' },
  { key: 'accent', label: 'Accent', group: 'core' },
  { key: 'bg-elevated', label: 'Panel', group: 'detail' },
  { key: 'surface-hover', label: 'Surface Hover', group: 'detail' },
  { key: 'border', label: 'Hairline', group: 'detail' },
  { key: 'border-strong', label: 'Strong Border', group: 'detail' },
  { key: 'fg-muted', label: 'Muted Text', group: 'detail' },
  { key: 'fg-subtle', label: 'Subtle Text', group: 'detail' },
  { key: 'accent-fg', label: 'Accent Text', group: 'detail' },
  { key: 'ok', label: 'Ready / OK', group: 'detail' },
  { key: 'warn', label: 'Caution', group: 'detail' },
  { key: 'danger', label: 'Error', group: 'detail' },
]

export const CORE_TOKEN_KEYS = ['bg', 'surface', 'fg', 'accent'] as const

const signals: Tokens = { ok: '#97efc0', warn: '#ffe08e', danger: '#ffb8b2' }

/** The only place the colours of the pages are written. The home page has its own, over the picture, in shell.css. */
export const PALETTE_PRESETS: PalettePreset[] = [
  {
    id: 'rio',
    name: 'Rio',
    tagline: 'Sugarloaf at sunset and by night',
    tokens: {
      day: {
        bg: '#2a1030',
        'bg-elevated': '#36163d',
        surface: '#47204e',
        'surface-hover': '#56295d',
        border: '#5f3366',
        'border-strong': '#84508a',
        fg: '#fff3e6',
        'fg-muted': '#e2c5d6',
        'fg-subtle': '#bf9db6',
        accent: '#ffb35c',
        'accent-fg': '#2a1030',
        ...signals,
      },
      night: {
        bg: '#0d1033',
        'bg-elevated': '#161a45',
        surface: '#222657',
        'surface-hover': '#2d326b',
        border: '#363b78',
        'border-strong': '#5c62a3',
        fg: '#fff1e6',
        'fg-muted': '#cfcbe8',
        'fg-subtle': '#a7a3c9',
        accent: '#ff7a45',
        'accent-fg': '#2a0d08',
        ...signals,
      },
    },
  },
  {
    id: 'nordeste',
    name: 'Nordeste',
    tagline: 'A hammock between coconut palms',
    tokens: {
      day: {
        bg: '#0f4650',
        'bg-elevated': '#16535d',
        surface: '#1f626c',
        'surface-hover': '#28707a',
        border: '#36808a',
        'border-strong': '#5aa0a8',
        fg: '#fff6e3',
        'fg-muted': '#dbeeea',
        'fg-subtle': '#a9cdcb',
        accent: '#ffcf5a',
        'accent-fg': '#2c1712',
        ...signals,
        danger: '#ffd3cf',
      },
      night: {
        bg: '#071c28',
        'bg-elevated': '#0e2836',
        surface: '#163544',
        'surface-hover': '#1e4354',
        border: '#264f61',
        'border-strong': '#47758a',
        fg: '#f6f0dc',
        'fg-muted': '#c3d3d4',
        'fg-subtle': '#93adb5',
        accent: '#8fd13f',
        'accent-fg': '#10230a',
        ...signals,
      },
    },
  },
]

const HEX_RE = /^#[\da-f]{6}$/i

export function isValidHex(value: string): boolean {
  return HEX_RE.test(value.trim())
}

export function normalizeHex(value: string): string {
  return value.trim().toLowerCase()
}

/** Afternoon from 6 to 18 h and night after it, by the clock of the PC. */
export function hourOf(now = new Date()): Hour {
  const hour = now.getHours()
  return hour >= 6 && hour < 18 ? 'day' : 'night'
}

export function getPreset(id: PresetId): PalettePreset {
  return PALETTE_PRESETS.find(preset => preset.id === id) ?? PALETTE_PRESETS[0]
}

/** A theme of an older version opens as Rio. */
export function detectActivePreset(theme: Theme): PresetId {
  return PALETTE_PRESETS.find(preset => preset.id === theme.preset)?.id ?? 'rio'
}

export function hasCustomTokenOverrides(theme: Theme): boolean {
  return Object.keys(theme.colors).length > 0
}

export function buildThemeForPreset(id: PresetId): Theme {
  return { preset: id, colors: {} }
}

export function resolveEffectiveTokens(theme: Theme, hour = hourOf()): Tokens {
  const resolved = { ...getPreset(detectActivePreset(theme)).tokens[hour] }
  for (const { key } of THEME_TOKENS) {
    const override = theme.colors[key]
    if (override && isValidHex(override)) resolved[key] = normalizeHex(override)
  }
  return resolved
}

export function contrastInkForHex(hex: string): string {
  const clean = hex.replace('#', '')
  const r = Number.parseInt(clean.slice(0, 2), 16)
  const g = Number.parseInt(clean.slice(2, 4), 16)
  const b = Number.parseInt(clean.slice(4, 6), 16)
  const luminance = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255
  return luminance > 0.54 ? '#0c0c0c' : '#ffffff'
}

export function applyThemeToDocument(theme: Theme, hour = hourOf()): void {
  const root = document.documentElement
  root.dataset.theme = detectActivePreset(theme)
  root.dataset.hour = hour
  for (const [key, value] of Object.entries(resolveEffectiveTokens(theme, hour))) root.style.setProperty('--' + key, value)
}

export function formatCssTokensSnippet(theme: Theme): string {
  const active = getPreset(detectActivePreset(theme))
  const resolved = resolveEffectiveTokens(theme)
  const lines = THEME_TOKENS.map(({ key }) => `  --${key}: ${resolved[key]};`)
  return `/* Agua de Coco Launcher — ${active.name} Palette */\n:root {\n  color-scheme: dark;\n${lines.join('\n')}\n}\n`
}
