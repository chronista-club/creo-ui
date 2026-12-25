import { afterEach, describe, expect, test } from 'bun:test'
import { __test__, wsLink } from './ws-link'

const originalWebSocket = globalThis.WebSocket

afterEach(() => {
  globalThis.WebSocket = originalWebSocket
})

class MockWebSocket {
  static readonly CONNECTING = 0
  static readonly OPEN = 1
  static readonly CLOSING = 2
  static readonly CLOSED = 3
  static instances: MockWebSocket[] = []

  readonly url: string
  readyState = MockWebSocket.CONNECTING
  private listeners = new Map<string, Set<(ev: unknown) => void>>()

  constructor(url: string) {
    this.url = url
    MockWebSocket.instances.push(this)
  }

  addEventListener(type: string, cb: (ev: unknown) => void): void {
    let set = this.listeners.get(type)
    if (!set) {
      set = new Set()
      this.listeners.set(type, set)
    }
    set.add(cb)
  }

  send(_text: string): void {}

  close(): void {
    this.readyState = MockWebSocket.CLOSED
    this.emit('close', {})
  }

  simulateOpen(): void {
    this.readyState = MockWebSocket.OPEN
    this.emit('open', {})
  }

  simulateFailClose(): void {
    this.readyState = MockWebSocket.CLOSED
    this.emit('error', {})
    this.emit('close', {})
  }

  private emit(type: string, ev: unknown): void {
    const set = this.listeners.get(type)
    if (!set) return
    for (const cb of set) cb(ev)
  }
}

describe('reconnectDelay', () => {
  test('doubles from 1s and caps at the max', () => {
    const delays = [0, 1, 2, 3, 4, 5, 6].map((n) => __test__.reconnectDelay(n, 30_000))
    expect(delays).toEqual([1_000, 2_000, 4_000, 8_000, 16_000, 30_000, 30_000])
  })

  test('respects a smaller cap', () => {
    expect(__test__.reconnectDelay(10, 5_000)).toBe(5_000)
  })
})

describe('wsLink dual-port fallback (:32000 -> :32010)', () => {
  test('immediately tries :32010 without backoff when :32000 refuses connection, and re-prefers :32000 on reconnect', async () => {
    MockWebSocket.instances = []
    globalThis.WebSocket = MockWebSocket as unknown as typeof WebSocket

    let opens = 0
    const link = wsLink(['ws://127.0.0.1:32000/link', 'ws://127.0.0.1:32010/link'], {
      maxDelayMs: 20,
    })
    link.onOpen(() => opens++)

    // 1) Dials :32000 first
    expect(MockWebSocket.instances.map((s) => s.url)).toEqual(['ws://127.0.0.1:32000/link'])

    // 2) :32000 fails before open -> immediately dials :32010 synchronously (zero timer wait!)
    MockWebSocket.instances[0]!.simulateFailClose()
    expect(MockWebSocket.instances.map((s) => s.url)).toEqual([
      'ws://127.0.0.1:32000/link',
      'ws://127.0.0.1:32010/link',
    ])

    MockWebSocket.instances[1]!.simulateOpen()
    expect(opens).toBe(1)
    expect(link.isOpen?.()).toBe(true)

    // 3) Standalone :32010 closes (yielding to vp daemon) -> next round dials :32000 first!
    MockWebSocket.instances[1]!.close()
    await new Promise((r) => setTimeout(r, 35))
    expect(MockWebSocket.instances[2]?.url).toBe('ws://127.0.0.1:32000/link')

    link.close()
  })
})
