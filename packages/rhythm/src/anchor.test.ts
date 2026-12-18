// memory: mem_1Chxvq4vBPGbtzYGYiyAx9
import { expect, test } from 'bun:test'
import { createRoot } from 'solid-js'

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
    const { ensureScrollTracker, windowScrollY } = await import('./anchor')
    window.scrollY = 500
    const release1 = ensureScrollTracker()
    expect(windowScrollY()).toBe(500)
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

test('同一ターンの capture 直後に共有 Anchor を読める', async () => {
  const oldWindow = globalThis.window
  const oldDocument = globalThis.document
  const oldCss = globalThis.CSS
  const element = {
    getBoundingClientRect: () => ({ x: 0, y: 0, left: 0, top: 0, width: 20, height: 20 }),
  }
  const scope = {
    querySelector: (selector: string) => (selector.includes('data-entity-icon') ? element : null),
  }
  Object.defineProperty(globalThis, 'window', {
    configurable: true,
    value: { scrollY: 0, location: { pathname: '/' } },
  })
  Object.defineProperty(globalThis, 'document', { configurable: true, value: scope })
  Object.defineProperty(globalThis, 'CSS', {
    configurable: true,
    value: { escape: (s: string) => s },
  })
  try {
    const { captureProjectAnchor, activeAnchor, clearActiveAnchor } = await import('./anchor')
    createRoot((dispose) => {
      const snap = captureProjectAnchor('a', 'to-detail', {
        scope: scope as unknown as ParentNode,
        toRoute: '/work/a',
      })
      expect(snap).not.toBeNull()
      expect(activeAnchor()?.projectId).toBe('a')
      clearActiveAnchor()
      expect(activeAnchor()).toBeNull()
      dispose()
    })
  } finally {
    Object.defineProperty(globalThis, 'window', { configurable: true, value: oldWindow })
    Object.defineProperty(globalThis, 'document', { configurable: true, value: oldDocument })
    Object.defineProperty(globalThis, 'CSS', { configurable: true, value: oldCss })
  }
})
