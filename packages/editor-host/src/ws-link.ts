import type { LinkTransport } from './link'

export interface WsLinkOptions {
  reconnect?: boolean
  maxDelayMs?: number
}

function reconnectDelay(attempt: number, maxDelayMs: number): number {
  return Math.min(1_000 * 2 ** attempt, maxDelayMs)
}

/** WebSocket LinkTransport with exponential-backoff reconnect; drops sends while closed (resynced via snapshot on open). */
export function wsLink(url: string, opts: WsLinkOptions = {}): LinkTransport {
  const reconnect = opts.reconnect ?? true
  const maxDelayMs = opts.maxDelayMs ?? 30_000
  const openHandlers = new Set<() => void>()
  const messageHandlers = new Set<(text: string) => void>()
  let socket: WebSocket | null = null
  let attempt = 0
  let timer: ReturnType<typeof setTimeout> | null = null
  let closed = false

  function schedule(): void {
    if (closed || !reconnect || timer) return
    const delay = reconnectDelay(attempt, maxDelayMs)
    attempt += 1
    timer = setTimeout(() => {
      timer = null
      connect()
    }, delay)
  }

  function connect(): void {
    if (closed || typeof WebSocket === 'undefined') return
    let ws: WebSocket
    try {
      ws = new WebSocket(url)
    } catch {
      schedule()
      return
    }
    socket = ws
    ws.addEventListener('open', () => {
      attempt = 0
      for (const cb of openHandlers) cb()
    })
    ws.addEventListener('message', (ev) => {
      if (typeof ev.data !== 'string') return
      for (const cb of messageHandlers) cb(ev.data)
    })
    ws.addEventListener('close', () => {
      if (socket === ws) socket = null
      schedule()
    })
    // error 後は必ず close が発火するため再接続は close に一本化する
    ws.addEventListener('error', () => {})
  }

  connect()

  return {
    send(text) {
      if (socket && socket.readyState === WebSocket.OPEN) socket.send(text)
    },
    onOpen(cb) {
      openHandlers.add(cb)
      return () => {
        openHandlers.delete(cb)
      }
    },
    onMessage(cb) {
      messageHandlers.add(cb)
      return () => {
        messageHandlers.delete(cb)
      }
    },
    isOpen() {
      return socket !== null && socket.readyState === WebSocket.OPEN
    },
    close() {
      closed = true
      if (timer) {
        clearTimeout(timer)
        timer = null
      }
      if (socket) {
        try {
          socket.close()
        } catch {
          // ignore
        }
        socket = null
      }
    },
  }
}

export const __test__ = { reconnectDelay }
