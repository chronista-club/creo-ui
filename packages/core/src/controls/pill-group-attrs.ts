export type CUPillGroupTone = 'brand' | 'surface'
export type CUPillGroupSize = 's' | 'm' | 'l'
export type CUPillGroupLabelDisplay = 'active' | 'always'

export const PILL_GROUP_GLIDE_MS = 280
export const PILL_GROUP_SETTLE_MS = 360
export const PILL_GROUP_INK_FLIP_RATIO = 0.42
export const PILL_GROUP_CURSOR_BEATS = 3
export const PILL_GROUP_DEFAULT_BPM = 82.7

export interface CUPillGroupOptions {
  /** 滑走ピルのトーン (default: `'brand'`) */
  tone?: CUPillGroupTone
  /** サイズ階層 (default: `'m'` = 32px rail / 24px pill) */
  size?: CUPillGroupSize
  /** ラベル表示モード: `'active'` は選択項目のみ展開＋非選択ツールチップ、`'always'` は常時表示 (default: `'active'`) */
  labelDisplay?: CUPillGroupLabelDisplay
  /** 追加 CSS class */
  class?: string
}

export interface CUPillGroupAttrs {
  class: string
  'data-tone': CUPillGroupTone
  'data-size': CUPillGroupSize | undefined
  'data-label-display': CUPillGroupLabelDisplay
}

/** `CUPillGroupOptions` からルート `.creo-pill-group` の DOM 属性を導出する純粋関数 */
export function cuPillGroupAttrs(opts: CUPillGroupOptions): CUPillGroupAttrs {
  return {
    class: opts.class ? `creo-pill-group ${opts.class}` : 'creo-pill-group',
    'data-tone': opts.tone ?? 'brand',
    'data-size': opts.size && opts.size !== 'm' ? opts.size : undefined,
    'data-label-display': opts.labelDisplay ?? 'active',
  }
}

/** Synchro Glide のイージング曲線 (`1 - (1 - t)^3.4`) */
export function easeOutPillGlide(t: number): number {
  if (!Number.isFinite(t)) return 1
  const clamped = Math.max(0, Math.min(1, t))
  return 1 - (1 - clamped) ** 3.4
}

/** 滑走中にターゲット項目の文字色を反転させる遅延時間 (ms) */
export function pillInkFlipDelayMs(glideMs = PILL_GROUP_GLIDE_MS): number {
  return Math.round(Math.max(0, glideMs) * PILL_GROUP_INK_FLIP_RATIO)
}

/** DTCG `rhythm.tempo.bpm` から一時フォーカスカーソル枠の減衰時間 (ms) を算出する純粋関数 */
export function pillCursorDecayDurationMs(
  bpm = PILL_GROUP_DEFAULT_BPM,
  beats = PILL_GROUP_CURSOR_BEATS,
): number {
  const safeBpm = Number.isFinite(bpm) && bpm > 0 ? bpm : PILL_GROUP_DEFAULT_BPM
  const safeBeats = Number.isFinite(beats) && beats > 0 ? beats : PILL_GROUP_CURSOR_BEATS
  return Math.round((safeBeats * 60_000) / safeBpm)
}
