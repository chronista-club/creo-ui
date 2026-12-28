import { describe, expect, it } from 'bun:test'
import {
  cuPillGroupAttrs,
  easeOutPillGlide,
  PILL_GROUP_DEFAULT_BPM,
  pillCursorDecayDurationMs,
  pillInkFlipDelayMs,
} from './pill-group-attrs'

describe('cuPillGroupAttrs & pure motion math', () => {
  it('derives default and custom root attributes cleanly', () => {
    expect(cuPillGroupAttrs({})).toEqual({
      class: 'creo-pill-group',
      'data-tone': 'brand',
      'data-size': undefined,
      'data-label-display': 'active',
    })

    expect(
      cuPillGroupAttrs({
        tone: 'surface',
        size: 'l',
        labelDisplay: 'always',
        class: 'hud-cluster',
      }),
    ).toEqual({
      class: 'creo-pill-group hud-cluster',
      'data-tone': 'surface',
      'data-size': 'l',
      'data-label-display': 'always',
    })
  })

  it('easeOutPillGlide is monotonic and exact at 0 and 1', () => {
    expect(easeOutPillGlide(0)).toBe(0)
    expect(easeOutPillGlide(1)).toBe(1)
    expect(easeOutPillGlide(-0.5)).toBe(0)
    expect(easeOutPillGlide(1.5)).toBe(1)
    expect(easeOutPillGlide(Number.NaN)).toBe(1)
    expect(easeOutPillGlide(0.5)).toBeGreaterThan(0.85)
  })

  it('computes 42% ink flip delay and 3-beat rhythm cursor decay duration', () => {
    expect(pillInkFlipDelayMs(280)).toBe(118)
    // 3 * 60_000 / 82.7 = 2176.54ms -> 2177ms
    expect(pillCursorDecayDurationMs(PILL_GROUP_DEFAULT_BPM, 3)).toBe(2177)
    expect(pillCursorDecayDurationMs(120, 3)).toBe(1500)
    expect(pillCursorDecayDurationMs(0, 3)).toBe(2177)
  })
})
