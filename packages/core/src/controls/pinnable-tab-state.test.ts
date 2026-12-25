import { describe, expect, test } from 'bun:test'
import {
  type CUPinnableTabSnapshot,
  closePinnableTab,
  createPinnableTabSnapshot,
  focusPinnableTab,
  isPinnableTabPinned,
  orderedPinnableTabIDs,
  parsePinnableTabSnapshot,
  pinPinnableTab,
  prunePinnableTabs,
  togglePinnableTab,
  unpinPinnableTab,
} from './pinnable-tab-state'

function assertInvariants<ID>(state: CUPinnableTabSnapshot<ID>): void {
  expect(new Set(state.pinnedIDs).size).toBe(state.pinnedIDs.length)
  if (state.previewID !== null) {
    expect(state.pinnedIDs.includes(state.previewID)).toBe(false)
  }
  const ordered = orderedPinnableTabIDs(state)
  if (state.activeID !== null) {
    expect(ordered.includes(state.activeID)).toBe(true)
  } else {
    expect(ordered.length).toBe(0)
  }
}

describe('CUPinnableTabSnapshot (Swift CUPinnableTabState parity)', () => {
  test('初期状態は空で不変条件を満たす', () => {
    const state = createPinnableTabSnapshot<string>()
    expect(state.pinnedIDs).toEqual([])
    expect(state.previewID).toBeNull()
    expect(state.activeID).toBeNull()
    expect(orderedPinnableTabIDs(state)).toEqual([])
    assertInvariants(state)
  })

  test('focus: 未ピン ID はプレビュー枠を置き換えて active になり、ピン済みはプレビューを保ったまま active になる', () => {
    let state = createPinnableTabSnapshot<string>()
    state = focusPinnableTab(state, 'a')
    expect(state.previewID).toBe('a')
    expect(state.activeID).toBe('a')
    expect(orderedPinnableTabIDs(state)).toEqual(['a'])
    assertInvariants(state)

    state = focusPinnableTab(state, 'b')
    expect(state.previewID).toBe('b')
    expect(state.activeID).toBe('b')
    expect(orderedPinnableTabIDs(state)).toEqual(['b'])
    assertInvariants(state)

    let pinnedState = createPinnableTabSnapshot<string>()
    pinnedState = pinPinnableTab(pinnedState, 'a')
    pinnedState = focusPinnableTab(pinnedState, 'b')
    pinnedState = focusPinnableTab(pinnedState, 'a')
    expect(pinnedState.previewID).toBe('b')
    expect(pinnedState.activeID).toBe('a')
    expect(orderedPinnableTabIDs(pinnedState)).toEqual(['a', 'b'])
    assertInvariants(pinnedState)
  })

  test('pin: プレビュー枠を固定タブへ昇格し、既存ピンへの再 pin は no-op', () => {
    let state = createPinnableTabSnapshot<string>()
    state = focusPinnableTab(state, 'a')
    state = pinPinnableTab(state, 'a')
    expect(state.pinnedIDs).toEqual(['a'])
    expect(state.previewID).toBeNull()
    expect(state.activeID).toBe('a')
    assertInvariants(state)

    let withPreview = createPinnableTabSnapshot<string>()
    withPreview = focusPinnableTab(withPreview, 'p')
    withPreview = pinPinnableTab(withPreview, 'x')
    expect(withPreview.pinnedIDs).toEqual(['x'])
    expect(withPreview.previewID).toBe('p')
    expect(withPreview.activeID).toBe('x')
    expect(orderedPinnableTabIDs(withPreview)).toEqual(['x', 'p'])
    assertInvariants(withPreview)

    let dup = createPinnableTabSnapshot<string>()
    dup = pinPinnableTab(dup, 'a')
    dup = pinPinnableTab(dup, 'b')
    const before = dup
    dup = pinPinnableTab(dup, 'a')
    expect(dup).toBe(before)
    expect(dup.pinnedIDs).toEqual(['a', 'b'])
    expect(dup.activeID).toBe('b')
    assertInvariants(dup)
  })

  test('unpin / togglePin: active 中ならプレビューへ降格、非 active なら除去', () => {
    let state = createPinnableTabSnapshot<string>()
    state = focusPinnableTab(state, 'p')
    state = pinPinnableTab(state, 'a')
    state = unpinPinnableTab(state, 'a')
    expect(state.pinnedIDs).toEqual([])
    expect(state.previewID).toBe('a')
    expect(state.activeID).toBe('a')
    assertInvariants(state)

    let inactive = createPinnableTabSnapshot<string>()
    inactive = pinPinnableTab(inactive, 'a')
    inactive = pinPinnableTab(inactive, 'b')
    inactive = focusPinnableTab(inactive, 'p')
    inactive = unpinPinnableTab(inactive, 'a')
    expect(inactive.pinnedIDs).toEqual(['b'])
    expect(inactive.previewID).toBe('p')
    expect(inactive.activeID).toBe('p')
    assertInvariants(inactive)

    let roundTrip = createPinnableTabSnapshot<string>()
    roundTrip = focusPinnableTab(roundTrip, 'a')
    roundTrip = togglePinnableTab(roundTrip, 'a')
    expect(isPinnableTabPinned(roundTrip, 'a')).toBe(true)
    expect(roundTrip.previewID).toBeNull()
    roundTrip = togglePinnableTab(roundTrip, 'a')
    expect(isPinnableTabPinned(roundTrip, 'a')).toBe(false)
    expect(roundTrip.previewID).toBe('a')
    expect(roundTrip.activeID).toBe('a')
    assertInvariants(roundTrip)
  })

  test('close: active タブを閉じると右隣（無ければ左隣）へフォールバックする', () => {
    let middle = createPinnableTabSnapshot<string>()
    middle = pinPinnableTab(middle, 'a')
    middle = pinPinnableTab(middle, 'b')
    middle = pinPinnableTab(middle, 'c')
    middle = focusPinnableTab(middle, 'b')
    middle = closePinnableTab(middle, 'b')
    expect(middle.pinnedIDs).toEqual(['a', 'c'])
    expect(middle.activeID).toBe('c')
    assertInvariants(middle)

    let toPreview = createPinnableTabSnapshot<string>()
    toPreview = pinPinnableTab(toPreview, 'a')
    toPreview = pinPinnableTab(toPreview, 'b')
    toPreview = focusPinnableTab(toPreview, 'p')
    toPreview = focusPinnableTab(toPreview, 'b')
    toPreview = closePinnableTab(toPreview, 'b')
    expect(toPreview.activeID).toBe('p')
    assertInvariants(toPreview)

    let previewClose = createPinnableTabSnapshot<string>()
    previewClose = pinPinnableTab(previewClose, 'a')
    previewClose = pinPinnableTab(previewClose, 'b')
    previewClose = focusPinnableTab(previewClose, 'p')
    previewClose = closePinnableTab(previewClose, 'p')
    expect(previewClose.previewID).toBeNull()
    expect(previewClose.activeID).toBe('b')
    assertInvariants(previewClose)

    let empty = focusPinnableTab(createPinnableTabSnapshot<string>(), 'a')
    empty = closePinnableTab(empty, 'a')
    expect(empty).toEqual(createPinnableTabSnapshot<string>())
    assertInvariants(empty)
  })

  test('prune: 孤児タブを掃除し最寄りの残存タブへ active を寄せる', () => {
    let state = createPinnableTabSnapshot<string>()
    state = pinPinnableTab(state, 'a')
    state = pinPinnableTab(state, 'b')
    state = pinPinnableTab(state, 'c')
    state = focusPinnableTab(state, 'b')
    state = prunePinnableTabs(state, ['a', 'c'])
    expect(state.pinnedIDs).toEqual(['a', 'c'])
    expect(state.activeID).toBe('c')
    assertInvariants(state)

    let tail = createPinnableTabSnapshot<string>()
    tail = pinPinnableTab(tail, 'a')
    tail = pinPinnableTab(tail, 'b')
    tail = focusPinnableTab(tail, 'p')
    tail = prunePinnableTabs(tail, new Set(['a']))
    expect(tail.activeID).toBe('a')
    expect(tail.previewID).toBeNull()
    assertInvariants(tail)
  })

  test('JSON / init 正規化: 壊れた不変条件を復元し Swift Codable 形式と往復できる', () => {
    const raw = '{"pinnedIDs":["a","b","a"],"previewID":"b","activeID":"zzz"}'
    const parsed = parsePinnableTabSnapshot<string>(raw)
    expect(parsed.pinnedIDs).toEqual(['a', 'b'])
    expect(parsed.previewID).toBeNull()
    expect(parsed.activeID).toBe('a')
    assertInvariants(parsed)

    const roundTrip = parsePinnableTabSnapshot<string>(JSON.stringify(parsed))
    expect(roundTrip).toEqual(parsed)
  })

  test('決定論的擬似乱数 2,000 ステップの操作列で不変条件が一度も崩れない', () => {
    let state = createPinnableTabSnapshot<string>()
    let seed = 0x5eedn
    const mask64 = (1n << 64n) - 1n
    const next = (): number => {
      seed = (seed * 6364136223846793005n + 1442695040888963407n) & mask64
      return Number(seed >> 33n)
    }
    const ids = ['a', 'b', 'c', 'd', 'e'] as const
    for (let step = 0; step < 2000; step++) {
      const id = ids[next() % ids.length]!
      switch (next() % 6) {
        case 0:
          state = focusPinnableTab(state, id)
          break
        case 1:
          state = pinPinnableTab(state, id)
          break
        case 2:
          state = unpinPinnableTab(state, id)
          break
        case 3:
          state = togglePinnableTab(state, id)
          break
        case 4:
          state = closePinnableTab(state, id)
          break
        default:
          state = prunePinnableTabs(
            state,
            ids.filter(() => next() % 4 !== 0),
          )
          break
      }
      assertInvariants(state)
    }
  })
})
