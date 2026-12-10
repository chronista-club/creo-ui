/** Supported built-in locales (`'ja'` source, `'en'` fallback). */
export type Locale = 'ja' | 'en'

/** Localized string map resolved via `locale -> en -> ja -> first defined -> fallback`. */
export interface LocalizedText {
  ja?: string
  en?: string
  [locale: string]: string | undefined
}

export type Messages = {
  [key: string]: LocalizedText | Messages
}
