import type { LinkTransport } from './link'

export interface WsLinkOptions {
  reconnect?: boolean
  maxDelayMs?: number
  /** Additional candidate URLs tried immediately in order when the primary URL fails before opening. */
  fallbackUrls?: readonly string[]
}

function reconnectDelay(attempt: number, maxDelayMs: number): number {
  return Math.min(1_000 * 2 ** attempt, maxDelayMs)
}

/**
 * WebSocket LinkTransport with ordered candidate fallback (e.g. `:32000` VP LinkHub → `:32010`
 * standalone `creo-inspector`) and exponential-backoff reconnect.
 *
 * - Within a connection round, if candidate `i` closes without opening, candidate `i + 1` is tried
 *   immediately without backoff delay.
 * - Once all candidates in a round fail, exponential backoff waits before restarting from candidate `0`.
 * - After any established connection closes, reconnection always restarts from candidate `0` (`:32000`)
 *   so surfaces automatically promote onto `vp daemon` when it starts.
 */
export function wsLink(url: string | readonly string[], opts: WsLinkOptions = {}): LinkTransport {
  const baseList = typeof url === 'string' ? [url] : [...url]
  const candidates = [...baseList, ...(opts.fallbackUrls ?? [])].filter((u) => u.length > 0)
  const reconnect = opts.reconnect ?? true
  const maxDelayMs = opts.maxDelayMs ?? 30_000
  const openHandlers = new Set<() => void>()
  const messageHandlers = new Set<(text: string) => void>()
  let socket: WebSocket | null = null
  let candidateIndex = 0
  let attempt = 0
  let timer: ReturnType<typeof setTimeout> | null = null
  let closed = false

  function scheduleNextRound(): void {
    if (closed || !reconnect || timer) return
    candidateIndex = 0
    const delay = reconnectDelay(attempt, maxDelayMs)
    attempt += 1
    timer = setTimeout(() => {
      timer = null
      connect()
    }, delay)
  }

  function handleFailedCandidate(): void {
    if (closed) return
    if (candidateIndex + 1 < candidates.length) {
      candidateIndex += 1
      connect()
      return
    }
    scheduleNextRound()
  }

  function connect(): void {
    if (closed || typeof WebSocket === 'undefined' || candidates.length === 0) return
    const targetUrl = candidates[candidateIndex] ?? candidates[0]
    if (!targetUrl) return
    let ws: WebSocket
    let opened = false
    try {
      ws = new WebSocket(targetUrl)
    } catch {
      handleFailedCandidate()
      return
    }
    socket = ws
    ws.addEventListener('open', () => {
      opened = true
      attempt = 0
      candidateIndex = 0
      for (const cb of openHandlers) cb()
    })
    ws.addEventListener('message', (ev) => {
      if (typeof ev.data !== 'string') return
      for (const cb of messageHandlers) cb(ev.data)
    })
    ws.addEventListener('close', () => {
      if (socket === ws) socket = null
      if (opened) {
        // An active session closed (e.g. standalone :32010 yielded to vp daemon :32000);
        // retry starting from primary candidate 0.
        scheduleNextRound()
      } else {
        handleFailedCandidate()
      }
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
