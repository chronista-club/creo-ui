/** Metadata for a built-in Creo theme (`tokens/color/themes/`). */
export interface ThemeInfo {
  id: string
  name: string
  family: string
  flavor: string
}

export const THEME_INFO: Record<string, ThemeInfo> = {
  'mint-dark': {
    id: 'mint-dark',
    name: 'Mint Dark',
    family: 'Creo',
    flavor: 'Dark theme with mint green accent — Creo Design System default',
  },
  'mint-light': {
    id: 'mint-light',
    name: 'Mint Light',
    family: 'Creo',
    flavor: 'Default light theme with mint green accent',
  },
  'sora-dark': {
    id: 'sora-dark',
    name: '空 (Sora) Dark',
    family: '空 (Sora)',
    flavor: 'Night sky-inspired dark theme',
  },
  'sora-light': {
    id: 'sora-light',
    name: '空 (Sora)',
    family: '空 (Sora)',
    flavor: 'Sky-inspired light theme with sky blue accent',
  },
  'contrast-dark': {
    id: 'contrast-dark',
    name: 'Paradox Dark',
    family: 'Contrast / Paradox',
    flavor: 'The paradox at nightfall — purple × pink × cyan が暗闇で際立つ',
  },
  'contrast-light': {
    id: 'contrast-light',
    name: 'Paradox Light',
    family: 'Contrast / Paradox',
    flavor: 'The paradox in daylight — 対立色が白の上で共存する矛盾',
  },
  'oldschool-dark': {
    id: 'oldschool-dark',
    name: 'Old School Dark',
    family: 'Old School',
    flavor: 'Retro natural dark theme — teal × orange',
  },
  'oldschool-light': {
    id: 'oldschool-light',
    name: 'Old School',
    family: 'Old School',
    flavor: 'Retro natural light theme — teal × orange',
  },
  'tale-dark': {
    id: 'tale-dark',
    name: 'Tale Dark',
    family: 'Tale',
    flavor: 'Storybook slate teal × mustard × terracotta — 物語、温もり',
  },
  'tale-light': {
    id: 'tale-light',
    name: 'Tale Light',
    family: 'Tale',
    flavor: 'Storybook slate teal × mustard × terracotta — 物語、温もり',
  },
  'ichimi-dark': {
    id: 'ichimi-dark',
    name: 'Ichimi Dark',
    family: 'Ichimi',
    flavor: '一味が支えます — deep aubergine × rose × crimson × sage mist',
  },
  'ichimi-light': {
    id: 'ichimi-light',
    name: 'Ichimi Light',
    family: 'Ichimi',
    flavor: '一味が支えます — deep aubergine × rose × crimson × sage mist',
  },
}

/** Built-in theme IDs (`mint-dark` default first). */
export const THEME_IDS = [
  'mint-dark',
  'mint-light',
  'sora-dark',
  'sora-light',
  'contrast-dark',
  'contrast-light',
  'oldschool-dark',
  'oldschool-light',
  'tale-dark',
  'tale-light',
  'ichimi-dark',
  'ichimi-light',
] as const

export type ThemeId = (typeof THEME_IDS)[number]

export const DEFAULT_THEME_ID: ThemeId = 'mint-dark'

/** Representative color token CSS variables displayed in theme swatch previews. */
export const SWATCH_ROWS: readonly { label: string; cssVar: string }[] = [
  { label: 'brand.primary', cssVar: '--color-brand-primary' },
  { label: 'brand.primary-hover', cssVar: '--color-brand-primary-hover' },
  { label: 'brand.primary-subtle', cssVar: '--color-brand-primary-subtle' },
  { label: 'brand.secondary', cssVar: '--color-brand-secondary' },
  { label: 'semantic.success', cssVar: '--color-semantic-success' },
  { label: 'semantic.warning', cssVar: '--color-semantic-warning' },
  { label: 'semantic.error', cssVar: '--color-semantic-error' },
  { label: 'semantic.info', cssVar: '--color-semantic-info' },
  { label: 'surface.bg-base', cssVar: '--color-surface-bg-base' },
  { label: 'surface.bg-subtle', cssVar: '--color-surface-bg-subtle' },
  { label: 'surface.surface', cssVar: '--color-surface-surface' },
  { label: 'surface.border', cssVar: '--color-surface-border' },
  { label: 'text.primary', cssVar: '--color-text-primary' },
  { label: 'text.secondary', cssVar: '--color-text-secondary' },
  { label: 'text.tertiary', cssVar: '--color-text-tertiary' },
] as const
