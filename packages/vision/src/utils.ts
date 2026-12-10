import type { Point3D } from './types'

/** 3D ユークリッド距離 */
export function distance3D(a: Point3D, b: Point3D): number {
  const dx = a.x - b.x
  const dy = a.y - b.y
  const dz = a.z - b.z
  return Math.sqrt(dx * dx + dy * dy + dz * dz)
}

/** 2D ユークリッド距離 (z 無視) */
export function distance2D(a: { x: number; y: number }, b: { x: number; y: number }): number {
  const dx = a.x - b.x
  const dy = a.y - b.y
  return Math.sqrt(dx * dx + dy * dy)
}

/** 親指先端と人差し指先端の 3D 距離が `threshold` (正規化座標、default 0.04) 未満なら `true` */
export function isPinchActive(thumbTip: Point3D, indexTip: Point3D, threshold = 0.04): boolean {
  return distance3D(thumbTip, indexTip) < threshold
}

/** 2 点の中点 */
export function pinchCenter(thumbTip: Point3D, indexTip: Point3D): Point3D {
  return {
    x: (thumbTip.x + indexTip.x) / 2,
    y: (thumbTip.y + indexTip.y) / 2,
    z: (thumbTip.z + indexTip.z) / 2,
  }
}

/** 角度 (deg) を `[-180, 180]` に正規化 */
export function normalizeAngle(deg: number): number {
  let n = deg % 360
  if (n > 180) n -= 360
  if (n < -180) n += 360
  return n
}

/** 数値を `[min, max]` にクランプ */
export function clamp(value: number, min: number, max: number): number {
  if (value < min) return min
  if (value > max) return max
  return value
}

/** 正規化 `[0, 1]` 座標をクランプして viewport px に変換 */
export function toViewportPixel(normalized: number, viewportSize: number): number {
  return clamp(normalized, 0, 1) * viewportSize
}
