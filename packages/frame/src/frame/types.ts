/** 1 slot の 3D 配置 (未指定 prop は 0 / scale=1 / opacity=1) */
export interface SlotPlacement {
  /** px (number) または任意 CSS length */
  x?: number | string
  y?: number | string
  z?: number | string
  /** deg */
  rotateX?: number
  rotateY?: number
  rotateZ?: number
  scale?: number
  /** [0, 1] */
  opacity?: number
}

/** 観察者の視線 (= CSS `perspective-origin`、number = px / string = CSS `<position>`) */
export interface Gaze {
  /** default '50%' */
  x?: number | string
  /** default '50%' */
  y?: number | string
}

/** Frame 遷移設定 */
export interface FrameTransition {
  /** ms (default 320) */
  duration?: number
  /** Easing token 名または CSS easing 文字列 (default 'spring') */
  easing?: string
}

/** 名前付き空間コンテナ (slots × perspective × gaze × transition) */
export interface Frame {
  id: string
  slots: Readonly<Record<string, SlotPlacement>>
  /** px (number) または CSS length。未指定時は `--frame-perspective-default` に fallback */
  perspective?: number | string
  /** Frame 既定の視点 (default 50% 50%)。runtime の `setGaze` が優先される */
  gaze?: Gaze
  transition?: FrameTransition
}
