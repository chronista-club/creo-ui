/** 全体目盛りとユーザーの選択窓は独立した軸。単位は BPM。 */
export interface TempoRuler {
  readonly domain: readonly [number, number]
  readonly base: number
  readonly window: readonly [number, number]
  readonly stops: readonly number[]
}
export const DEFAULT_BPM = 82.7
export const DEFAULT_TEMPO_RULER: TempoRuler = Object.freeze({
  domain: Object.freeze([30, 240] as const),
  base: DEFAULT_BPM,
  window: Object.freeze([52.7, 142.7] as const),
  stops: Object.freeze([52.7, 82.7, 112.7, 142.7]),
})
export function clampTempo(bpm: number, ruler = DEFAULT_TEMPO_RULER): number {
  return Number.isFinite(bpm)
    ? Math.max(ruler.domain[0], Math.min(ruler.domain[1], bpm))
    : ruler.base
}
export function tempoPosition(bpm: number, ruler = DEFAULT_TEMPO_RULER): number {
  const value = Number.isFinite(bpm) ? bpm : ruler.base
  return Math.max(0, Math.min(1, (value - ruler.window[0]) / (ruler.window[1] - ruler.window[0])))
}
export function tempoAt(position: number, ruler = DEFAULT_TEMPO_RULER): number {
  if (!Number.isFinite(position)) return ruler.base
  return ruler.window[0] + Math.max(0, Math.min(1, position)) * (ruler.window[1] - ruler.window[0])
}
