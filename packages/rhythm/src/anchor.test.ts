// memory: mem_1Chxvq4vBPGbtzYGYiyAx9
import { expect, test } from 'bun:test'

test('スクロール監視は共有され、最後の利用者で解除される', async () => {
  const oldWindow = globalThis.window
  const events: string[] = []
  Object.defineProperty(globalThis, 'window', {
    configurable: true,
    value: {
      scrollY: 0,
      addEventListener: (name: string) => events.push(`add:${name}`),
      removeEventListener: (name: string) => events.push(`remove:${name}`),
    },
  })
  try {
    const { ensureScrollTracker } = await import('./anchor')
    const release1 = ensureScrollTracker()
    const release2 = ensureScrollTracker()
    expect(events).toEqual(['add:scroll'])
    release1()
    expect(events).toEqual(['add:scroll'])
    release1()
    expect(events).toEqual(['add:scroll'])
    release2()
    expect(events).toEqual(['add:scroll', 'remove:scroll'])
  } finally {
    Object.defineProperty(globalThis, 'window', { configurable: true, value: oldWindow })
  }
})
