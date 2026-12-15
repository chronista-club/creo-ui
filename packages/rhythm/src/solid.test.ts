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
