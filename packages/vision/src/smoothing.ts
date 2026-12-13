/** 速度適応型ローパスフィルタ (One-Euro Filter: `minCutoff` Hz + `beta * |v|`) */
export class OneEuroFilter {
  private prev: number | null = null
  private prevDeriv = 0
  private prevTime: number | null = null

  constructor(
    private minCutoff = 1.0,
    private beta = 0.0,
    private dCutoff = 1.0,
  ) {}

  /** 指定 `timestamp` (ms) における値を平滑化 (`dt <= 0` は前回値を返す) */
  filter(value: number, timestamp: number): number {
    if (this.prev === null || this.prevTime === null) {
      this.prev = value
      this.prevTime = timestamp
      return value
    }
    const dt = (timestamp - this.prevTime) / 1000
    if (dt <= 0) return this.prev

    const rawDeriv = (value - this.prev) / dt
    const dAlpha = this.smoothingFactor(this.dCutoff, dt)
    const smoothedDeriv = dAlpha * rawDeriv + (1 - dAlpha) * this.prevDeriv

    const cutoff = this.minCutoff + this.beta * Math.abs(smoothedDeriv)
    const alpha = this.smoothingFactor(cutoff, dt)
    const smoothed = alpha * value + (1 - alpha) * this.prev

    this.prev = smoothed
    this.prevDeriv = smoothedDeriv
    this.prevTime = timestamp
    return smoothed
  }

  /** 内部状態を初期化 (ストリーム再開時用) */
  reset(): void {
    this.prev = null
    this.prevDeriv = 0
    this.prevTime = null
  }

  private smoothingFactor(cutoff: number, dt: number): number {
    const tau = 1 / (2 * Math.PI * cutoff)
    return 1 / (1 + tau / dt)
  }
}

/** 3 軸独立の `OneEuroFilter` グループ */
export class Point3DSmoother {
  private fx: OneEuroFilter
  private fy: OneEuroFilter
  private fz: OneEuroFilter

  constructor(minCutoff = 1.0, beta = 0.0) {
    this.fx = new OneEuroFilter(minCutoff, beta)
    this.fy = new OneEuroFilter(minCutoff, beta)
    this.fz = new OneEuroFilter(minCutoff, beta)
  }

  filter(
    p: { x: number; y: number; z: number },
    timestamp: number,
  ): {
    x: number
    y: number
    z: number
  } {
    return {
      x: this.fx.filter(p.x, timestamp),
      y: this.fy.filter(p.y, timestamp),
      z: this.fz.filter(p.z, timestamp),
    }
  }

  reset(): void {
    this.fx.reset()
    this.fy.reset()
    this.fz.reset()
  }
}

export interface SmoothingOptions {
  /** default `true` */
  enabled?: boolean
  /** 停止時の cutoff 周波数 (Hz, default 1.0) */
  minCutoff?: number
  /** 速度比例の cutoff 増加係数 (default 0.0) */
  beta?: number
  /** `center` (0.5) 基準の感度係数 (default 1.0) */
  gain?: number
}

/** `center` (default 0.5) 基準で `center + (value - center) * gain` を適用 */
export function applyGain(value: number, gain: number, center = 0.5): number {
  return center + (value - center) * gain
}
