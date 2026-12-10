import { type FlipOptions, flip } from './flip'
import { respectsReducedMotion } from './reduced-motion'
import { type EasingName, ease } from './tokens'

/** `morphFrame()` オプション (全 slot に共通適用) */
export type MorphFrameOptions = FlipOptions & {
  /** `prevRects` に無い新規 slot の入場演出 (default `'none'`) */
  enter?: 'none' | 'fade' | FadeInOptions
}

export interface FadeInOptions {
  /** ms (default 220) */
  duration?: number
  /** ms (default 0、`fill: 'backwards'` により delay 中は opacity 0) */
  delay?: number
  /** token 名または CSS easing (default `'out'`) */
  easing?: string | EasingName
}

const KNOWN_EASINGS: ReadonlySet<string> = new Set(['linear', 'in', 'out', 'in-out', 'spring'])

/** 要素を opacity 0 → 1 で再生 (`prefers-reduced-motion` 時は `null`、`fill: 'backwards'`) */
export function fadeIn(el: HTMLElement, options: FadeInOptions = {}): Animation | null {
  if (respectsReducedMotion()) return null
  const easing = options.easing ?? 'out'
  return el.animate([{ opacity: 0 }, { opacity: 1 }], {
    duration: options.duration ?? 220,
    delay: options.delay ?? 0,
    easing: KNOWN_EASINGS.has(easing) ? ease(easing as EasingName) : easing,
    fill: 'backwards',
  })
}

/** Layout 変化前の複数 slot の bounding rect を一括計測 */
export function measureSlots(
  elementsByName: ReadonlyMap<string, HTMLElement>,
): Map<string, DOMRect> {
  const rects = new Map<string, DOMRect>()
  for (const [name, el] of elementsByName) {
    rects.set(name, el.getBoundingClientRect())
  }
  return rects
}

/**
 * 複数 slot を一括 FLIP morph し、完走した `Animation[]` を返す。
 * `Animation.finished` は cancel / unmount 時に `AbortError` で reject するため、
 * `Promise.allSettled` で個別観測して fulfilled のみ返す (連続切替・unmount 競合で throw しない)。
 */
export function morphFrame(
  elementsByName: ReadonlyMap<string, HTMLElement>,
  prevRects: ReadonlyMap<string, DOMRect>,
  options: MorphFrameOptions = {},
): Promise<Animation[]> {
  const animations: Animation[] = []

  const { enter = 'none', ...flipOptions } = options
  for (const [name, el] of elementsByName) {
    const prev = prevRects.get(name)
    const anim = prev
      ? flip(el, prev, flipOptions)
      : enter === 'none'
        ? null
        : fadeIn(el, enter === 'fade' ? {} : enter)
    if (anim) animations.push(anim)
  }

  if (animations.length === 0) return Promise.resolve([])

  return Promise.allSettled(animations.map((a) => a.finished)).then((results) =>
    animations.filter((_, i) => results[i]?.status === 'fulfilled'),
  )
}
