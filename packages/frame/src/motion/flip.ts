import { respectsReducedMotion } from './reduced-motion'
import { type EasingName, ease } from './tokens'

export interface FlipOptions {
  /** ms (default 220) */
  duration?: number
  /** CSS easing 文字列または token 名 (default 'spring') */
  easing?: string | EasingName
  /** ms (default 0) */
  delay?: number
  /** WAAPI fill mode (default 'backwards') */
  fill?: FillMode
  /** `'xy'` = 左上基点で幅・高さ個別 scale (default) / `'uniform'` = 中心基点で面積比等方 scale / `'none'` = 中心間 translate のみ */
  scale?: FlipScale
}

/** `flip()` のサイズ差補間モード */
export type FlipScale = 'xy' | 'uniform' | 'none'

const KNOWN_EASING_NAMES: ReadonlySet<string> = new Set(['linear', 'in', 'out', 'in-out', 'spring'])

function resolveEasing(value: string | EasingName | undefined): string {
  if (!value) return ease('spring')
  if (KNOWN_EASING_NAMES.has(value)) return ease(value as EasingName)
  return value
}

/** Layout 変化前の要素 bounding rect を計測 (`flip()` の `prevRect` 用) */
export function measureRect(el: Element): DOMRect {
  return el.getBoundingClientRect()
}

/**
 * FLIP アニメーションを実行。
 * `prefers-reduced-motion: reduce` 時、または移動 < 1px かつ scale 差 < 0.001 の場合は `null` を返す。
 */
export function flip(
  el: HTMLElement,
  prevRect: DOMRect,
  options: FlipOptions = {},
): Animation | null {
  if (respectsReducedMotion()) return null

  const newRect = el.getBoundingClientRect()
  const mode = options.scale ?? 'xy'
  const sw = newRect.width === 0 ? 1 : prevRect.width / newRect.width
  const sh = newRect.height === 0 ? 1 : prevRect.height / newRect.height
  const anchorLeft = mode === 'xy' ? 0 : 0.5
  const dx =
    prevRect.left + prevRect.width * anchorLeft - (newRect.left + newRect.width * anchorLeft)
  const dy =
    prevRect.top + prevRect.height * anchorLeft - (newRect.top + newRect.height * anchorLeft)
  const uniform = Math.sqrt(sw * sh)
  const [sx, sy] = mode === 'xy' ? [sw, sh] : mode === 'uniform' ? [uniform, uniform] : [1, 1]

  if (
    Math.abs(dx) < 1 &&
    Math.abs(dy) < 1 &&
    Math.abs(sx - 1) < 0.001 &&
    Math.abs(sy - 1) < 0.001
  ) {
    return null
  }

  // 基点を keyframe 側に入れて要素の CSS `transform-origin` に依存させない
  const transformOrigin = mode === 'xy' ? '0 0' : '50% 50%'
  const from =
    mode === 'xy'
      ? `translate(${dx}px, ${dy}px) scale(${sx}, ${sy})`
      : mode === 'uniform'
        ? `translate(${dx}px, ${dy}px) scale(${sx})`
        : `translate(${dx}px, ${dy}px)`
  const to =
    mode === 'xy'
      ? 'translate(0, 0) scale(1, 1)'
      : mode === 'uniform'
        ? 'translate(0, 0) scale(1)'
        : 'translate(0, 0)'
  return el.animate(
    [
      { transform: from, transformOrigin },
      { transform: to, transformOrigin },
    ],
    {
      duration: options.duration ?? 220,
      easing: resolveEasing(options.easing),
      delay: options.delay ?? 0,
      fill: options.fill ?? 'backwards',
    },
  )
}
