export type EasingName = 'linear' | 'in' | 'out' | 'in-out' | 'spring'
export type DurationName = 'instant' | 'fast' | 'normal' | 'slow' | 'lazy'

const EASING_VALUES: Record<EasingName, string> = {
  linear: 'linear',
  in: 'cubic-bezier(0.4, 0, 1, 1)',
  out: 'cubic-bezier(0, 0, 0.2, 1)',
  'in-out': 'cubic-bezier(0.4, 0, 0.2, 1)',
  spring: 'cubic-bezier(0.2, 0.8, 0.2, 1)',
}

const DURATION_VALUES: Record<DurationName, number> = {
  instant: 80,
  fast: 160,
  normal: 220,
  slow: 320,
  lazy: 480,
}

/** 静的 easing 値を返す (SSR 安全) */
export function ease(name: EasingName): string {
  return EASING_VALUES[name]
}

/** 静的 duration 値 (ms) を返す (SSR 安全) */
export function duration(name: DurationName): number {
  return DURATION_VALUES[name]
}

/** `--motion-easing-{name}` を runtime 解決 (非 browser 環境・未定義時は静的値に fallback) */
export function easeFromCss(name: EasingName): string {
  if (typeof document === 'undefined') return EASING_VALUES[name]
  const v = getComputedStyle(document.documentElement)
    .getPropertyValue(`--motion-easing-${name}`)
    .trim()
  return v || EASING_VALUES[name]
}

/** `--motion-duration-{name}` を ms 数値で runtime 解決 (非 browser 環境・未定義時は静的値に fallback) */
export function durationFromCss(name: DurationName): number {
  if (typeof document === 'undefined') return DURATION_VALUES[name]
  const raw = getComputedStyle(document.documentElement)
    .getPropertyValue(`--motion-duration-${name}`)
    .trim()
  if (!raw) return DURATION_VALUES[name]
  const parsed = Number.parseFloat(raw)
  return Number.isFinite(parsed) ? parsed : DURATION_VALUES[name]
}
