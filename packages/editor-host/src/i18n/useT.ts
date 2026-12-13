import { useLocale } from './locale'
import type { Locale, LocalizedText } from './types'

/** Pure `LocalizedText` resolver (`locale -> en -> ja -> first defined -> fallback`). */
export function translate(text: LocalizedText, locale: Locale, fallback = ''): string {
  const primary = text[locale]
  if (primary != null) return primary
  if (text.en != null) return text.en
  if (text.ja != null) return text.ja
  for (const key of Object.keys(text)) {
    const v = text[key]
    if (typeof v === 'string') return v
  }
  return fallback
}

/** Reactive Solid hook returning a locale-bound `translate` function. */
export function useT(): (text: LocalizedText, fallback?: string) => string {
  const { locale } = useLocale()
  return (text, fallback = '') => translate(text, locale(), fallback)
}
