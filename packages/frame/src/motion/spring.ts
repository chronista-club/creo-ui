export interface SpringOptions {
  /** Spring 定数 k (default 280) */
  stiffness?: number
  /** 粘性定数 c (default 20) */
  damping?: number
  /** 質量 m (default 1) */
  mass?: number
  /** 初速度 v0 (default 0) */
  initialVelocity?: number
  /** 静定閾値 `|x - 1| < precision` (default: `springCurve` は 0.001、`springEasing` は 0.01) */
  precision?: number
  /** `linear()` に出力する分割数 (default 60) */
  samples?: number
}

export type SpringPreset = 'gentle' | 'wobbly' | 'stiff' | 'slow' | 'tight'

type SpringPresetParams = Required<Pick<SpringOptions, 'stiffness' | 'damping' | 'mass'>>

const SPRING_PRESETS: Readonly<Record<SpringPreset, SpringPresetParams>> = {
  gentle: { stiffness: 120, damping: 14, mass: 1 },
  wobbly: { stiffness: 180, damping: 12, mass: 1 },
  stiff: { stiffness: 280, damping: 24, mass: 1 },
  slow: { stiffness: 80, damping: 16, mass: 1 },
  tight: { stiffness: 300, damping: 30, mass: 1 },
}

/** Preset 名から物理パラメータを取得 */
export function springPreset(name: SpringPreset): Readonly<SpringOptions> {
  return SPRING_PRESETS[name]
}

/** 時間外部化 Spring 曲線 (underdamped 時は `position` が 1 を超えて overshoot しうる) */
export interface SpringCurve {
  /** 経過秒 → 進行度 (0 → ≈1) */
  position(elapsedSeconds: number): number
  /** `|x - 1| < precision` に静定するまでの秒数 */
  settleTime: number
}

/** 物理パラメータまたは preset から `SpringCurve` を生成 */
export function springCurve(preset: SpringPreset): SpringCurve
export function springCurve(options?: SpringOptions): SpringCurve
export function springCurve(arg?: SpringPreset | SpringOptions): SpringCurve {
  const options: SpringOptions = typeof arg === 'string' ? SPRING_PRESETS[arg] : (arg ?? {})
  const k = options.stiffness ?? 280
  const c = options.damping ?? 20
  const m = options.mass ?? 1
  const v0 = options.initialVelocity ?? 0
  const precision = options.precision ?? 0.001

  const position = positionFn(k, c, m, v0)
  return { position, settleTime: findSettleTime(position, precision) }
}

/** Spring を WAAPI `linear(...)` easing 文字列 (Chrome 113+ / Safari 17+) に変換 */
export function springEasing(preset: SpringPreset): string
export function springEasing(options?: SpringOptions): string
export function springEasing(arg?: SpringPreset | SpringOptions): string {
  const options: SpringOptions = typeof arg === 'string' ? SPRING_PRESETS[arg] : (arg ?? {})
  const samples = options.samples ?? 60
  // 見えない尾 (<1%) まで duration に引き伸ばすと前半に動きが詰まるため precision 既定は 0.01 とし、残差を比例配分する
  const { position, settleTime } = springCurve({ ...options, precision: options.precision ?? 0.01 })
  const residual = 1 - position(settleTime)

  const points: number[] = []
  for (let i = 0; i <= samples; i++) {
    const t = (i / samples) * settleTime
    points.push(position(t) + residual * (i / samples))
  }

  points[points.length - 1] = 1

  return `linear(${points.map((p) => p.toFixed(4)).join(', ')})`
}

// ζ ≥ 1 (overdamped 含む) は critical-damped 近似解を使用 (終端 1 への収束は保証)
function positionFn(k: number, c: number, m: number, v0: number): (t: number) => number {
  const omegaN = Math.sqrt(k / m)
  const zeta = c / (2 * Math.sqrt(k * m))

  if (zeta < 1) {
    const omegaD = omegaN * Math.sqrt(1 - zeta * zeta)
    return (t: number) => {
      const e = Math.exp(-zeta * omegaN * t)
      const cosTerm = Math.cos(omegaD * t)
      const sinTerm = ((zeta * omegaN + v0) / omegaD) * Math.sin(omegaD * t)
      return 1 - e * (cosTerm + sinTerm)
    }
  }

  return (t: number) => {
    const e = Math.exp(-omegaN * t)
    return 1 - e * (1 + omegaN * t)
  }
}

function findSettleTime(position: (t: number) => number, precision: number): number {
  const maxTime = 10
  const dt = 1 / 120

  for (let t = 0; t <= maxTime; t += dt) {
    const x = position(t)
    if (Math.abs(x - 1) < precision) {
      const stillStable = Math.abs(position(t + 0.1) - 1) < precision
      if (stillStable) return t
    }
  }
  return 1.5
}
