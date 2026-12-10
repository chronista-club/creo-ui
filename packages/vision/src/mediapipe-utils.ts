import type { Point3D } from './types'

/** 3D vector を単位長に正規化 (zero vector はそのまま返し NaN を防ぐ) */
export function normalizeVector(v: Point3D): Point3D {
  const len = Math.sqrt(v.x * v.x + v.y * v.y + v.z * v.z)
  if (len === 0) return { x: 0, y: 0, z: 0 }
  return { x: v.x / len, y: v.y / len, z: v.z / len }
}

/**
 * Column-major 4x4 変換行列を ZYX Tait-Bryan Euler 角 (deg) に変換。
 * pitch = +下向き、yaw = +右向き、roll = +右肩下がり。
 */
export function matrixToEuler(matrix: ArrayLike<number>): {
  pitch: number
  yaw: number
  roll: number
} {
  const r13 = matrix[8] ?? 0
  const r21 = matrix[1] ?? 0
  const r22 = matrix[5] ?? 1
  const r23 = matrix[9] ?? 0
  const r33 = matrix[10] ?? 1

  const RAD_TO_DEG = 180 / Math.PI
  return {
    pitch: Math.asin(clampToRange(-r23, -1, 1)) * RAD_TO_DEG,
    yaw: Math.atan2(r13, r33) * RAD_TO_DEG,
    roll: Math.atan2(r21, r22) * RAD_TO_DEG,
  }
}

function clampToRange(v: number, min: number, max: number): number {
  if (v < min) return min
  if (v > max) return max
  return v
}
