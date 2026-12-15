// memory: mem_1Chxvq4vBPGbtzYGYiyAx9
import { expect, test } from 'bun:test'
import * as tempo from './tempo'

test('非対称ウィンドウの基軸は左1/3、4刻印は30 BPM刻み', () => {
  expect(tempo.DEFAULT_TEMPO_RULER).toEqual({
    domain: [30, 240],
    base: 82.7,
    window: [52.7, 142.7],
    stops: [52.7, 82.7, 112.7, 142.7],
  })
  expect(tempo.tempoPosition(82.7)).toBeCloseTo(1 / 3)
})
test('選択窓とエンジン許容範囲を分け、範囲外は端に収める', () => {
  expect(tempo.tempoAt(-1)).toBe(52.7)
  expect(tempo.tempoAt(2)).toBe(142.7)
  expect(tempo.clampTempo(200)).toBe(200)
  expect(tempo.clampTempo(500)).toBe(240)
  expect(tempo.clampTempo(Number.NaN)).toBe(82.7)
})
