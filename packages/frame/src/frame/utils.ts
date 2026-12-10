import type { Gaze, SlotPlacement } from './types'

/** 未配置 slot 用デフォルト placement */
export const DEFAULT_PLACEMENT: Readonly<SlotPlacement> = Object.freeze({
  x: 0,
  y: 0,
  z: 0,
  rotateX: 0,
  rotateY: 0,
  rotateZ: 0,
  scale: 1,
  opacity: 1,
})

/** CSS length 文字列に正規化 (number → `{n}px`、undefined → `'0'`) */
export function formatLength(value: number | string | undefined): string {
  if (value === undefined) return '0'
  if (typeof value === 'number') return `${value}px`
  return value
}

/** Placement を `translate3d → rotateX → rotateY → rotateZ → scale` 順の CSS transform に変換 */
export function buildTransformString(p: SlotPlacement): string {
  const x = formatLength(p.x)
  const y = formatLength(p.y)
  const z = formatLength(p.z)
  const rx = p.rotateX ?? 0
  const ry = p.rotateY ?? 0
  const rz = p.rotateZ ?? 0
  const sc = p.scale ?? 1
  return (
    `translate3d(${x}, ${y}, ${z})` +
    ` rotateX(${rx}deg)` +
    ` rotateY(${ry}deg)` +
    ` rotateZ(${rz}deg)` +
    ` scale(${sc})`
  )
}

/** base に override を shallow merge (override 優先) */
export function mergePlacement(
  base: SlotPlacement,
  override: SlotPlacement | undefined,
): SlotPlacement {
  if (!override) return base
  return { ...base, ...override }
}

/** Perspective を CSS length 文字列に正規化 (undefined → `var(--frame-perspective-default, 1400px)`) */
export function formatPerspective(value: number | string | undefined): string {
  if (value === undefined) return 'var(--frame-perspective-default, 1400px)'
  if (typeof value === 'number') return `${value}px`
  return value
}

/** デフォルト視点 (`50% 50%`) */
export const DEFAULT_GAZE: Readonly<Gaze> = Object.freeze({ x: '50%', y: '50%' })

function formatGazeAxis(value: number | string | undefined, fallback: string): string {
  if (value === undefined) return fallback
  if (typeof value === 'number') return `${value}px`
  return value
}

/** Gaze を CSS `perspective-origin` 文字列 (`{x} {y}`、未指定軸は `50%`) に変換 */
export function formatGaze(gaze: Gaze | undefined): string {
  const x = formatGazeAxis(gaze?.x, '50%')
  const y = formatGazeAxis(gaze?.y, '50%')
  return `${x} ${y}`
}
