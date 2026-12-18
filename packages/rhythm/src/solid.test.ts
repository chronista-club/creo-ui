// memory: mem_1Chxvq4vBPGbtzYGYiyAx9
import { expect, test } from 'bun:test'
import { createRoot, createSignal } from 'solid-js'
import {
  createPresenceController,
  createPresenceHandoffController,
  subscribeFieldPulse,
} from './solid'

test('PresenceController は owner の破棄時に RAF を即解除する', () => {
  const oldWindow = globalThis.window
  const oldRaf = globalThis.requestAnimationFrame
  const oldCancel = globalThis.cancelAnimationFrame
  const pending = new Set<number>()
  let nextId = 0
  Object.defineProperty(globalThis, 'window', {
    configurable: true,
    value: { matchMedia: () => ({ matches: false }) },
  })
  globalThis.requestAnimationFrame = (() => {
    const id = ++nextId
    pending.add(id)
    return id
  }) as typeof requestAnimationFrame
  globalThis.cancelAnimationFrame = ((id: number) => {
    pending.delete(id)
  }) as typeof cancelAnimationFrame
  try {
    createRoot((dispose) => {
      const controller = createPresenceController({ initial: 'gone' })
      controller.enter()
      expect(pending.size).toBe(1)
      controller.toggle()
      expect(pending.size).toBe(0)
      controller.enter()
      expect(pending.size).toBe(1)
      dispose()
      expect(pending.size).toBe(0)
    })
  } finally {
    Object.defineProperty(globalThis, 'window', { configurable: true, value: oldWindow })
    globalThis.requestAnimationFrame = oldRaf
    globalThis.cancelAnimationFrame = oldCancel
  }
})

test('Pulse購読の解除は冪等で、最後の購読まで RAF を保つ', () => {
  const oldWindow = globalThis.window
  const oldRaf = globalThis.requestAnimationFrame
  const oldCancel = globalThis.cancelAnimationFrame
  const pending = new Set<number>()
  let nextId = 0
  Object.defineProperty(globalThis, 'window', {
    configurable: true,
    value: { matchMedia: () => ({ matches: false }) },
  })
  globalThis.requestAnimationFrame = (() => {
    const id = ++nextId
    pending.add(id)
    return id
  }) as typeof requestAnimationFrame
  globalThis.cancelAnimationFrame = ((id: number) => {
    pending.delete(id)
  }) as typeof cancelAnimationFrame
  try {
    const release1 = subscribeFieldPulse()
    const release2 = subscribeFieldPulse()
    release1()
    release1()
    expect(pending.size).toBe(1)
    release2()
    expect(pending.size).toBe(0)
  } finally {
    Object.defineProperty(globalThis, 'window', { configurable: true, value: oldWindow })
    globalThis.requestAnimationFrame = oldRaf
    globalThis.cancelAnimationFrame = oldCancel
  }
})

test('HandoffController はキー変更で RAF を開始する', async () => {
  const oldWindow = globalThis.window
  const oldRaf = globalThis.requestAnimationFrame
  const oldCancel = globalThis.cancelAnimationFrame
  const pending = new Set<number>()
  let nextId = 0
  Object.defineProperty(globalThis, 'window', {
    configurable: true,
    value: { matchMedia: () => ({ matches: false }) },
  })
  globalThis.requestAnimationFrame = (() => {
    const id = ++nextId
    pending.add(id)
    return id
  }) as typeof requestAnimationFrame
  globalThis.cancelAnimationFrame = ((id: number) => {
    pending.delete(id)
  }) as typeof cancelAnimationFrame
  try {
    await new Promise<void>((resolve) =>
      createRoot((dispose) => {
        const [active, setActive] = createSignal('a')
        createPresenceHandoffController(active)
        setActive('b')
        queueMicrotask(() => {
          expect(pending.size).toBe(1)
          dispose()
          expect(pending.size).toBe(0)
          resolve()
        })
      }),
    )
  } finally {
    Object.defineProperty(globalThis, 'window', { configurable: true, value: oldWindow })
    globalThis.requestAnimationFrame = oldRaf
    globalThis.cancelAnimationFrame = oldCancel
  }
})

test('Reduce Motion の Handoff は各切替で一度だけ完了を通知し RAF を開始しない', async () => {
  const oldWindow = globalThis.window
  const oldRaf = globalThis.requestAnimationFrame
  let frames = 0
  let settled = 0
  let disposeOwner = () => {}
  Object.defineProperty(globalThis, 'window', {
    configurable: true,
    value: { matchMedia: () => ({ matches: true }) },
  })
  globalThis.requestAnimationFrame = (() => ++frames) as typeof requestAnimationFrame
  try {
    const { state, setActive } = createRoot((dispose) => {
      disposeOwner = dispose
      const [active, setActive] = createSignal('a')
      const state = createPresenceHandoffController(active, {
        onSettled: () => settled++,
      })
      return { state, setActive }
    })
    await new Promise<void>((resolve) => queueMicrotask(resolve))
    expect(settled).toBe(0)
    setActive('b')
    await new Promise<void>((resolve) => queueMicrotask(resolve))
    expect(state().activeKey).toBe('b')
    expect(state().slots).toHaveLength(1)
    expect(state().slots[0]?.presence.phase).toBe('dwelling')
    expect(settled).toBe(1)
    setActive('c')
    await new Promise<void>((resolve) => queueMicrotask(resolve))
    expect(state().activeKey).toBe('c')
    expect(settled).toBe(2)
    expect(frames).toBe(0)
  } finally {
    disposeOwner()
    Object.defineProperty(globalThis, 'window', { configurable: true, value: oldWindow })
    globalThis.requestAnimationFrame = oldRaf
  }
})

test('最初の RAF 前に元のキーへ戻っても Handoff 完了を通知する', async () => {
  const oldWindow = globalThis.window
  const oldRaf = globalThis.requestAnimationFrame
  const oldCancel = globalThis.cancelAnimationFrame
  const pending = new Set<number>()
  let nextId = 0
  let settled = 0
  let disposeOwner = () => {}
  Object.defineProperty(globalThis, 'window', {
    configurable: true,
    value: { matchMedia: () => ({ matches: false }) },
  })
  globalThis.requestAnimationFrame = (() => {
    const id = ++nextId
    pending.add(id)
    return id
  }) as typeof requestAnimationFrame
  globalThis.cancelAnimationFrame = (id) => {
    pending.delete(id)
  }
  try {
    const { state, setActive } = createRoot((dispose) => {
      disposeOwner = dispose
      const [active, setActive] = createSignal('a')
      return {
        state: createPresenceHandoffController(active, { onSettled: () => settled++ }),
        setActive,
      }
    })
    await new Promise<void>((resolve) => queueMicrotask(resolve))
    expect(settled).toBe(0)
    setActive('b')
    await new Promise<void>((resolve) => queueMicrotask(resolve))
    expect(pending.size).toBe(1)
    setActive('a')
    await new Promise<void>((resolve) => queueMicrotask(resolve))
    expect(state().activeKey).toBe('a')
    expect(state().slots).toHaveLength(1)
    expect(pending.size).toBe(0)
    expect(settled).toBe(1)
  } finally {
    disposeOwner()
    Object.defineProperty(globalThis, 'window', { configurable: true, value: oldWindow })
    globalThis.requestAnimationFrame = oldRaf
    globalThis.cancelAnimationFrame = oldCancel
  }
})

test('完了 callback から購読を開始しても RAF は一つで解除後は残らない', () => {
  const oldWindow = globalThis.window
  const oldRaf = globalThis.requestAnimationFrame
  const oldCancel = globalThis.cancelAnimationFrame
  const pending = new Map<number, FrameRequestCallback>()
  let nextId = 0
  let releasePulse = () => {}
  let disposeOwner = () => {}
  Object.defineProperty(globalThis, 'window', {
    configurable: true,
    value: { matchMedia: () => ({ matches: false }) },
  })
  globalThis.requestAnimationFrame = (callback) => {
    const id = ++nextId
    pending.set(id, callback)
    return id
  }
  globalThis.cancelAnimationFrame = (id) => {
    pending.delete(id)
  }
  try {
    createRoot((dispose) => {
      disposeOwner = dispose
      createPresenceHandoffController(() => 'a', {
        initialPhase: 'entering',
        enterBeats: () => 0.001,
        onSettled: () => {
          releasePulse = subscribeFieldPulse()
        },
      })
    })
    expect(pending.size).toBe(1)
    const frame = pending.entries().next().value
    if (!frame) throw new Error('RAF が予約されていません')
    pending.delete(frame[0])
    frame[1](16)
    expect(pending.size).toBe(1)
    releasePulse()
    disposeOwner()
    expect(pending.size).toBe(0)
  } finally {
    releasePulse()
    disposeOwner()
    Object.defineProperty(globalThis, 'window', { configurable: true, value: oldWindow })
    globalThis.requestAnimationFrame = oldRaf
    globalThis.cancelAnimationFrame = oldCancel
  }
})

test('同じ RAF の先行 callback で破棄した owner には完了を通知しない', () => {
  const oldWindow = globalThis.window
  const oldRaf = globalThis.requestAnimationFrame
  const oldCancel = globalThis.cancelAnimationFrame
  const pending = new Map<number, FrameRequestCallback>()
  let nextId = 0
  let disposeA = () => {}
  let disposeB = () => {}
  let settledB = 0
  Object.defineProperty(globalThis, 'window', {
    configurable: true,
    value: { matchMedia: () => ({ matches: false }) },
  })
  globalThis.requestAnimationFrame = (callback) => {
    pending.set(++nextId, callback)
    return nextId
  }
  globalThis.cancelAnimationFrame = (id) => {
    pending.delete(id)
  }
  try {
    createRoot((dispose) => {
      disposeA = dispose
      createPresenceHandoffController(() => 'a', {
        initialPhase: 'entering',
        enterBeats: () => 0.001,
        onSettled: () => disposeB(),
      })
    })
    createRoot((dispose) => {
      disposeB = dispose
      createPresenceHandoffController(() => 'b', {
        initialPhase: 'entering',
        enterBeats: () => 0.001,
        onSettled: () => settledB++,
      })
    })
    const frame = pending.entries().next().value
    if (!frame) throw new Error('RAF が予約されていません')
    pending.delete(frame[0])
    frame[1](16)
    expect(settledB).toBe(0)
    expect(pending.size).toBe(0)
  } finally {
    disposeA()
    disposeB()
    Object.defineProperty(globalThis, 'window', { configurable: true, value: oldWindow })
    globalThis.requestAnimationFrame = oldRaf
    globalThis.cancelAnimationFrame = oldCancel
  }
})
