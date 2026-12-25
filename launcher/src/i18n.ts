import type { Language } from './types'

export const LAUNCHER_LANGUAGES: readonly [Language, string][] = [
  ['auto', 'Follow system language'],
  ['en', 'English'],
  ['pt-BR', 'Português (Brasil)'],
]

type Locale = Exclude<Language, 'auto'>
type Messages = Readonly<Record<string, string>>

// Load only the language the player needs.
const catalogs: Record<Locale, () => Promise<Messages>> = {
  en: async () => ({}),
  'pt-BR': async () => (await import('./locales/pt-BR')).default,
}

let language: Locale = 'en'
let messages: Messages = {}
let request = 0

export function systemLocale(tags: readonly string[]): Locale {
  for (const tag of tags) {
    try {
      const locale = new Intl.Locale(tag.replaceAll('_', '-'))
      const code = locale.language
      if (code === 'pt') return 'pt-BR'
      if (Object.hasOwn(catalogs, code)) return code as Locale
    } catch {
      // Ignore malformed OS language tags.
    }
  }
  return 'en'
}

/** Keep the saved preference separate from the language currently displayed. */
export async function setLanguage(value: string, system: string | null): Promise<Language | null> {
  const serial = ++request
  const preference = Object.hasOwn(catalogs, value) ? value as Locale : 'auto'
  const next = preference === 'auto' ? systemLocale(system ? [system] : navigator.languages) : preference
  const table = await catalogs[next]()
  if (serial !== request) return null
  messages = table
  language = next
  document.documentElement.lang = next
  document.documentElement.dir = 'ltr'
  return preference
}

export function getLanguage(): Locale {
  return language
}

/** Joins short facts in one line, such as a date and a slot count. */
export function listSeparator(): string {
  const language = getLanguage()
  return ', '
}

export function t(source: string, ...args: (string | number)[]): string {
  const text = Object.hasOwn(messages, source) ? messages[source] : source
  if (!args.length) return text
  // Keep the two operands together in an RTL sentence. The inner isolates
  // still protect each operand (including Arabic digits and localized units).
  const template = false
    ? text.replace(/\{\d+\}\s*[/-]\s*\{\d+\}/g, '\u2066$&\u2069')
    : text
  const formatted = template.replace(/\{(\d+)\}/g, (key, index) => {
    const value = args[Number(index)]
    if (value == null) return key
    // Keep paths, hardware names and dimensions readable inside Arabic sentences.
    return String(value)
  })
  // Runtime downloads also join two separately formatted sizes with a slash.
  // Keep each value with its unit and the separator between two LTR runs.
  return formatted
}
