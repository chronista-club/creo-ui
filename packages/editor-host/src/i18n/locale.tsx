import type { JSX } from '@solidjs/web'
import { type Accessor, createContext, createSignal, type Setter, useContext } from 'solid-js'
import type { Locale } from './types'

interface LocaleContextValue {
  locale: Accessor<Locale>
  setLocale: Setter<Locale>
}

const LocaleContext = createContext<LocaleContextValue | null>(null)

/** Detect `'ja'` or `'en'` (fallback) from `navigator.language` (SSR-safe). */
export function detectLocale(): Locale {
  if (typeof navigator === 'undefined') return 'en'
  const lang = navigator.language?.toLowerCase() ?? ''
  if (lang.startsWith('ja')) return 'ja'
  return 'en'
}

export interface LocaleProviderProps {
  initial?: Locale
  children: JSX.Element
}

/** Provide reactive locale state to descendant `useLocale()` / `useT()` consumers. */
export function LocaleProvider(props: LocaleProviderProps): JSX.Element {
  const [locale, setLocale] = createSignal<Locale>(props.initial ?? detectLocale())
  return LocaleContext({
    value: { locale, setLocale },
    get children() {
      return props.children
    },
  })
}

/** Read `{ locale, setLocale }`; falls back to a non-throwing read-only detected locale outside `LocaleProvider`. */
export function useLocale(): LocaleContextValue {
  const ctx = useContext(LocaleContext)
  if (ctx) return ctx
  const [locale] = createSignal<Locale>(detectLocale())
  const setLocale: Setter<Locale> = () => locale()
  return { locale, setLocale }
}
