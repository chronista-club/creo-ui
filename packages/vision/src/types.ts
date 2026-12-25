/** 3D 点 (`x`, `y` ∈ [0, 1] 正規化 viewport 座標、`z` = depth proxy) */
export interface Point3D {
  x: number
  y: number
  z: number
}

/** 親指・人差し指のピンチ状態 */
export interface HandPinch {
  active: boolean
  /** 正規化 viewport 座標 */
  x: number
  y: number
  z: number
  /** [0, 1] */
  confidence: number
}

/** 人差し指のポインティング方向 */
export interface HandPointing {
  origin: Point3D
  /** 単位ベクトル */
  direction: Point3D
  confidence: number
}

/** 顔の傾き (Tait-Bryan Euler 角, deg) */
export interface HeadPose {
  /** +下向き */
  pitch: number
  /** +右向き */
  yaw: number
  /** +右肩下がり */
  roll: number
  confidence: number
}

/** 顔の存在・注視状態 */
export interface FaceMesh {
  present: boolean
  focused: boolean
  expression?: 'neutral' | 'smile' | 'surprise' | 'frown'
  confidence: number
}

/** 離散ジェスチャーイベント */
export interface GestureEvent {
  type: 'wave' | 'nod' | 'shake' | 'pinch-tap' | 'palm-open'
  /** ms epoch */
  timestamp: number
  /** [0, 1] */
  confidence: number
}

/** Vision 開始・実行エラーの分類 */
export type VisionErrorKind = 'permission' | 'unavailable' | 'runtime'

/** Vision システム全体の稼働・権限状態 */
export interface VisionState {
  ready: boolean
  enabled: boolean
  permission: 'unknown' | 'granted' | 'denied' | 'pending'
  error?: string
  errorKind?: VisionErrorKind
}

/** Vision 設定 */
export interface VisionConfig {
  /** default `'user'` */
  camera?: 'user' | 'environment'
  /** 目標 FPS (default 30) */
  sampleRate?: number
  /** default `false` (明示 opt-in) */
  enabled?: boolean
}
