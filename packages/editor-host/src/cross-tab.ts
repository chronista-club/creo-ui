import type { EditorHost } from './types'

export interface CrossTabOptions {
  channel?: string
  namespace?: string
}

type Msg =
  | { t: 'set'; id: string; value: unknown; origin: string }
  | { t: 'hello'; origin: string }
  | { t: 'snapshot'; values: Record<string, unknown>; origin: string }

function defaultChannelName(namespace: string): string {
  return `@chronista-club/creo-ui-editor-host:${namespace}`
}

function generateTabId(): string {
  if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
    return crypto.randomUUID()
  }
  return `tab-${Math.random().toString(36).slice(2)}-${Date.now().toString(36)}`
}

/** Synchronize `EditorHost` field values across same-origin tabs via `BroadcastChannel`; returns an uninstall callback. */
export function installCrossTabSync(host: EditorHost, opts: CrossTabOptions = {}): () => void {
  if (typeof window === 'undefined' || typeof BroadcastChannel === 'undefined') {
    console.warn('[creoEditor/cross-tab] BroadcastChannel が未対応の環境です')
    return () => {}
  }

  const namespace = opts.namespace ?? '@chronista-club/creo-ui-editor-host'
  const channelName = opts.channel ?? defaultChannelName(namespace)
  const tabId = generateTabId()
  const channel = new BroadcastChannel(channelName)

  const onMessage = (ev: MessageEvent<Msg>): void => {
    const msg = ev.data
    if (!msg || typeof msg !== 'object') return
    if (msg.origin === tabId) return

    if (msg.t === 'set') {
      if (!host.getField(msg.id)) return
      host.setValue(msg.id, msg.value, { silent: true })
    } else if (msg.t === 'snapshot') {
      for (const [id, value] of Object.entries(msg.values)) {
        if (!host.getField(id)) continue
        host.setValue(id, value, { silent: true })
      }
    } else if (msg.t === 'hello') {
      const values = host.values()
      const snapshot: Msg = { t: 'snapshot', values, origin: tabId }
      try {
        channel.postMessage(snapshot)
      } catch {
        // ignore
      }
    }
  }
  channel.addEventListener('message', onMessage)

  const unsubscribeChange = host.onAnyChange((id, value) => {
    const msg: Msg = { t: 'set', id, value, origin: tabId }
    try {
      channel.postMessage(msg)
    } catch {
      // ignore
    }
  })

  try {
    channel.postMessage({ t: 'hello', origin: tabId } satisfies Msg)
  } catch {
    // ignore
  }

  return () => {
    channel.removeEventListener('message', onMessage)
    unsubscribeChange()
    try {
      channel.close()
    } catch {
      // ignore
    }
  }
}

export const __test__ = { defaultChannelName, generateTabId }
