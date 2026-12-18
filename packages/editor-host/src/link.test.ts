import { describe, expect, test } from 'bun:test'
import type { ComponentTreeNode } from './component-tree'
import { createEditorHost } from './host'
import {
  DEFAULT_LINK_URL,
  installLink,
  LINK_VERSION,
  type LinkInbound,
  type LinkOutbound,
  type LinkTransport,
  parseInbound,
  toLinkField,
  toLinkSelection,
  toLinkTree,
} from './link'
import type { EditorField, SelectionInfo } from './types'

function numberField(overrides: Partial<EditorField<number>> = {}): EditorField<number> {
  return {
    id: 'token.foo',
    label: 'Foo',
    type: 'number',
    semantic: 'tool',
    initial: 10,
    constraints: { min: 0, max: 100, step: 1, unit: 'px' },
    ...overrides,
  }
}

function makeRect(): DOMRect {
  return {
    x: 0,
    y: 0,
    width: 10,
    height: 10,
    top: 0,
    right: 10,
    bottom: 10,
    left: 0,
    toJSON: () => ({}),
  } as DOMRect
}

function fakeTransport(opts: { open?: boolean } = {}) {
  const sent: LinkOutbound[] = []
  const openHandlers = new Set<() => void>()
  const messageHandlers = new Set<(text: string) => void>()
  let open = opts.open ?? false
  let closed = false
  const transport: LinkTransport = {
    send: (text) => {
      sent.push(JSON.parse(text) as LinkOutbound)
    },
    onOpen: (cb) => {
      openHandlers.add(cb)
      return () => openHandlers.delete(cb)
    },
    onMessage: (cb) => {
      messageHandlers.add(cb)
      return () => messageHandlers.delete(cb)
    },
    isOpen: () => open,
    close: () => {
      closed = true
    },
  }
  return {
    transport,
    sent,
    get closed() {
      return closed
    },
    simulateOpen() {
      open = true
      for (const cb of openHandlers) cb()
    },
    receive(msg: LinkInbound | Record<string, unknown>) {
      for (const cb of messageHandlers) cb(JSON.stringify(msg))
    },
  }
}

const kinds = (sent: LinkOutbound[]): string[] => sent.map((m) => m.t)

describe('toLinkField', () => {
  test('keeps the declarative part and drops functions', () => {
    const field = numberField({
      id: 'a',
      scope: 'component',
      group: 'card',
      order: 3,
      role: 'user',
      persistence: 'localStorage',
      cssVar: '--_card__pad',
      short: 'A1 UNFOLD',
      accent: '#44C2B5',
      apply: () => {},
    })
    const link = toLinkField(field)
    expect(link).toEqual({
      id: 'a',
      label: 'Foo',
      type: 'number',
      semantic: 'tool',
      scope: 'component',
      group: 'card',
      order: 3,
      role: 'user',
      persistence: 'localStorage',
      constraints: { min: 0, max: 100, step: 1, unit: 'px' },
      initial: 10,
      cssVar: '--_card__pad',
      short: 'A1 UNFOLD',
      accent: '#44C2B5',
    })
    expect('apply' in link).toBe(false)
    expect(JSON.parse(JSON.stringify(link))).toEqual(link)
  })

  test('omits absent optionals instead of emitting undefined keys', () => {
    const link = toLinkField(numberField({ id: 'b', constraints: undefined }))
    expect(Object.keys(link).sort()).toEqual(['id', 'initial', 'label', 'semantic', 'type'])
  })
})

describe('toLinkSelection', () => {
  test('drops element / rect and keeps ids', () => {
    const info: SelectionInfo = {
      targetId: 'card-1',
      fieldIds: ['a', 'b'],
      componentId: 'card',
      rect: makeRect(),
    }
    expect(toLinkSelection(info)).toEqual({
      targetId: 'card-1',
      fieldIds: ['a', 'b'],
      componentId: 'card',
    })
    expect(toLinkSelection(null)).toBeNull()
  })
})

describe('parseInbound', () => {
  test('accepts set, mode, get, pick, reset, and select_node messages', () => {
    expect(parseInbound('{"t":"set","id":"a","value":5}')).toEqual({ t: 'set', id: 'a', value: 5 })
    expect(parseInbound('{"t":"mode","mode":"on"}')).toEqual({ t: 'mode', mode: 'on' })
    expect(parseInbound('{"t":"get"}')).toEqual({ t: 'get' })
    expect(parseInbound('{"t":"pick","active":true}')).toEqual({ t: 'pick', active: true })
    expect(parseInbound('{"t":"pick","active":false}')).toEqual({ t: 'pick', active: false })
    expect(parseInbound('{"t":"reset"}')).toEqual({ t: 'reset' })
    expect(parseInbound('{"t":"reset","id":"a"}')).toEqual({ t: 'reset', id: 'a' })
    expect(parseInbound('{"t":"select_node","id":"card/btn"}')).toEqual({
      t: 'select_node',
      id: 'card/btn',
    })
  })

  test('rejects garbage, unknown kinds and malformed payloads', () => {
    expect(parseInbound('not json')).toBeNull()
    expect(parseInbound('42')).toBeNull()
    expect(parseInbound('{"t":"select","targetId":"x"}')).toBeNull()
    expect(parseInbound('{"t":"set","id":7}')).toBeNull()
    expect(parseInbound('{"t":"mode","mode":"maybe"}')).toBeNull()
    expect(parseInbound('{"t":"pick","active":"yes"}')).toBeNull()
    expect(parseInbound('{"t":"reset","id":""}')).toBeNull()
    expect(parseInbound('{"t":"reset","id":99}')).toBeNull()
    expect(parseInbound('{"t":"select_node","id":""}')).toBeNull()
  })
})

describe('toLinkTree', () => {
  test('serializes ComponentTreeNode recursively without DOM elements', () => {
    const fakeEl = {} as Element
    const tree: ComponentTreeNode[] = [
      {
        key: 'card',
        componentId: 'card',
        label: 'Card',
        element: fakeEl,
        count: 1,
        knobCount: 2,
        children: [
          {
            key: 'card/btn',
            componentId: 'btn',
            label: 'Button',
            element: fakeEl,
            count: 3,
            knobCount: 4,
            children: [],
          },
        ],
      },
    ]
    const out = toLinkTree(tree)
    expect(out).toEqual([
      {
        id: 'card',
        componentId: 'card',
        label: 'Card',
        count: 1,
        knobCount: 2,
        children: [
          {
            id: 'card/btn',
            componentId: 'btn',
            label: 'Button',
            count: 3,
            knobCount: 4,
            children: [],
          },
        ],
      },
    ])
    expect(JSON.parse(JSON.stringify(out))).toEqual(out)
  })
})

describe('installLink / outbound', () => {
  test('sends hello and a full snapshot when the transport opens', () => {
    const host = createEditorHost({ initialMode: 'on' })
    host.register([numberField({ id: 'a', initial: 1 })])
    host.select({ targetId: 'card-1', fieldIds: ['a'], rect: makeRect() })
    const fake = fakeTransport()
    installLink(host, { transport: fake.transport, app: 'creo-ui', surface: 's1' })

    expect(fake.sent).toHaveLength(0)
    fake.simulateOpen()

    expect(kinds(fake.sent)).toEqual(['hello', 'mode', 'fields', 'selection', 'values'])
    expect(fake.sent[0]).toEqual({ t: 'hello', v: LINK_VERSION, app: 'creo-ui', surface: 's1' })
    expect(fake.sent[1]).toEqual({ t: 'mode', mode: 'on' })
    expect(fake.sent[2]).toEqual({
      t: 'fields',
      fields: [toLinkField(host.getField('a') as EditorField)],
    })
    expect(fake.sent[3]).toEqual({
      t: 'selection',
      selection: { targetId: 'card-1', fieldIds: ['a'] },
    })
    expect(fake.sent[4]).toEqual({ t: 'values', values: { a: 1 } })
  })

  test('sends the snapshot immediately when the transport is already open', () => {
    const host = createEditorHost()
    const fake = fakeTransport({ open: true })
    installLink(host, { transport: fake.transport, app: 'x' })
    expect(kinds(fake.sent)).toEqual(['hello', 'mode', 'fields', 'selection', 'values'])
  })

  test('mirrors local changes: set / mode / fields / selection', () => {
    const host = createEditorHost()
    const fake = fakeTransport({ open: true })
    installLink(host, { transport: fake.transport, app: 'x' })
    fake.sent.length = 0

    const unregister = host.register([numberField({ id: 'a', initial: 1 })])
    host.setValue('a', 2)
    host.enable()
    host.select({ targetId: 'card-1', fieldIds: ['a'], rect: makeRect() })
    host.disable()
    unregister()

    expect(fake.sent).toEqual([
      { t: 'fields', fields: [toLinkField(numberField({ id: 'a', initial: 1 }))] },
      { t: 'set', id: 'a', value: 2 },
      { t: 'mode', mode: 'on' },
      { t: 'selection', selection: { targetId: 'card-1', fieldIds: ['a'] } },
      { t: 'mode', mode: 'off' },
      { t: 'selection', selection: null },
      { t: 'fields', fields: [] },
    ])
  })

  test('uninstall stops mirroring and closes the transport', () => {
    const host = createEditorHost()
    const fake = fakeTransport({ open: true })
    const uninstall = installLink(host, { transport: fake.transport, app: 'x' })
    host.register([numberField({ id: 'a', initial: 1 })])
    fake.sent.length = 0

    uninstall()
    host.setValue('a', 5)
    host.enable()
    expect(fake.sent).toHaveLength(0)
    expect(fake.closed).toBe(true)
  })
})

describe('installLink / inbound', () => {
  test('set applies to a known field without echoing it back', () => {
    const host = createEditorHost()
    host.register([numberField({ id: 'a', initial: 1 })])
    const fake = fakeTransport({ open: true })
    installLink(host, { transport: fake.transport, app: 'x' })
    const seen: number[] = []
    host.subscribe<number>('a', (v) => seen.push(v))
    fake.sent.length = 0

    fake.receive({ t: 'set', id: 'a', value: 42 })

    expect(host.getValue<number>('a')).toBe(42)
    expect(seen).toEqual([42])
    expect(fake.sent).toHaveLength(0)
  })

  test('set for an unknown field is ignored', () => {
    const host = createEditorHost()
    const fake = fakeTransport({ open: true })
    installLink(host, { transport: fake.transport, app: 'x' })
    fake.receive({ t: 'set', id: 'ghost', value: 1 })
    expect(host.getValue('ghost')).toBeUndefined()
  })

  test('remote mode off still reports the selection it cleared (review #178-1)', () => {
    const host = createEditorHost({ initialMode: 'on' })
    host.select({ targetId: 'card-1', fieldIds: ['a'], rect: makeRect() })
    const fake = fakeTransport({ open: true })
    installLink(host, { transport: fake.transport, app: 'x' })
    fake.sent.length = 0

    fake.receive({ t: 'mode', mode: 'off' })

    expect(host.selection()).toBeNull()
    expect(fake.sent).toEqual([{ t: 'selection', selection: null }])
  })

  test('mode switches the host without echo', () => {
    const host = createEditorHost()
    const fake = fakeTransport({ open: true })
    installLink(host, { transport: fake.transport, app: 'x' })
    fake.sent.length = 0

    fake.receive({ t: 'mode', mode: 'on' })
    expect(host.mode()).toBe('on')
    fake.receive({ t: 'mode', mode: 'off' })
    expect(host.mode()).toBe('off')
    expect(fake.sent).toHaveLength(0)
  })

  test('get replies with the snapshot (without hello)', () => {
    const host = createEditorHost()
    host.register([numberField({ id: 'a', initial: 1 })])
    const fake = fakeTransport({ open: true })
    installLink(host, { transport: fake.transport, app: 'x' })
    fake.sent.length = 0

    fake.receive({ t: 'get' })
    expect(kinds(fake.sent)).toEqual(['mode', 'fields', 'selection', 'values'])
  })

  test('garbage on the wire is ignored', () => {
    const host = createEditorHost()
    const fake = fakeTransport({ open: true })
    installLink(host, { transport: fake.transport, app: 'x' })
    fake.sent.length = 0
    fake.receive({ t: 'select', targetId: 'x' })
    fake.receive({ t: 'set', id: 42, value: 1 })
    expect(fake.sent).toHaveLength(0)
    expect(host.mode()).toBe('off')
  })

  test('remote pick toggles picking hook, auto-enables mode, and mirrors picking changes', () => {
    const host = createEditorHost()
    let pickingState = false
    const pickingListeners = new Set<(active: boolean) => void>()
    const setPicking = (next: boolean) => {
      if (pickingState === next) return
      pickingState = next
      for (const cb of pickingListeners) cb(next)
    }
    const fake = fakeTransport({ open: true })
    installLink(host, {
      transport: fake.transport,
      app: 'x',
      picking: {
        active: () => pickingState,
        set: setPicking,
        subscribe: (cb) => {
          pickingListeners.add(cb)
          return () => pickingListeners.delete(cb)
        },
      },
    })
    expect(kinds(fake.sent)).toEqual(['hello', 'mode', 'picking', 'fields', 'selection', 'values'])
    fake.sent.length = 0

    fake.receive({ t: 'pick', active: true })
    expect(host.mode()).toBe('on')
    expect(pickingState).toBe(true)
    expect(fake.sent).toEqual([
      { t: 'mode', mode: 'on' },
      { t: 'picking', active: true },
    ])

    fake.sent.length = 0
    setPicking(false)
    expect(fake.sent).toEqual([{ t: 'picking', active: false }])
  })

  test('remote reset restores single field or all fields while skipping readonly-text', () => {
    const host = createEditorHost({ initialMode: 'on' })
    host.register([
      numberField({ id: 'a', initial: 10 }),
      numberField({ id: 'b', initial: 20 }),
      {
        id: 'ro',
        label: 'Readonly',
        type: 'readonly-text',
        semantic: 'tool',
        initial: 'v1',
      },
    ])
    host.setValue('a', 55)
    host.setValue('b', 77)
    host.setValue('ro', 'v2')
    const fake = fakeTransport({ open: true })
    installLink(host, { transport: fake.transport, app: 'x' })
    fake.sent.length = 0

    fake.receive({ t: 'reset', id: 'ro' })
    expect(host.getValue('ro')).toBe('v2')
    expect(fake.sent).toHaveLength(0)

    fake.receive({ t: 'reset', id: 'a' })
    expect(host.getValue('a')).toBe(10)
    expect(host.getValue('b')).toBe(77)
    expect(fake.sent).toEqual([{ t: 'set', id: 'a', value: 10 }])

    fake.sent.length = 0
    fake.receive({ t: 'reset' })
    expect(host.getValue('b')).toBe(20)
    expect(host.getValue('ro')).toBe('v2')
    expect(fake.sent).toEqual([{ t: 'set', id: 'b', value: 20 }])
  })

  test('tree snapshot and remote select_node bridge DOM discovery without leaking DOM nodes', () => {
    const host = createEditorHost()
    const selectedIds: string[] = []
    const fake = fakeTransport({ open: true })
    installLink(host, {
      transport: fake.transport,
      app: 'x',
      tree: {
        snapshot: () => [
          { id: 'card', componentId: 'card', label: 'Card', count: 1, knobCount: 2, children: [] },
        ],
        select: (id) => {
          selectedIds.push(id)
          host.select({ targetId: 'Card', componentId: 'card', fieldIds: [], rect: makeRect() })
        },
      },
    })
    expect(kinds(fake.sent)).toEqual(['hello', 'mode', 'fields', 'selection', 'values', 'tree'])
    fake.sent.length = 0

    fake.receive({ t: 'select_node', id: 'card' })
    expect(host.mode()).toBe('on')
    expect(selectedIds).toEqual(['card'])
    expect(fake.sent).toEqual([
      { t: 'mode', mode: 'on' },
      { t: 'selection', selection: { targetId: 'Card', componentId: 'card', fieldIds: [] } },
      {
        t: 'tree',
        nodes: [
          { id: 'card', componentId: 'card', label: 'Card', count: 1, knobCount: 2, children: [] },
        ],
      },
    ])
  })

  test('theme_vars applies --color-* overrides and clear_theme/cleanup removes them', () => {
    const host = createEditorHost()
    const fake = fakeTransport({ open: true })
    const props = new Map<string, string>()
    const themeTarget = {
      setProperty(name: string, value: string) {
        props.set(name, value)
      },
      removeProperty(name: string) {
        props.delete(name)
      },
    }
    const dispose = installLink(host, { transport: fake.transport, app: 'x', themeTarget })

    fake.receive({
      t: 'theme_vars',
      vars: {
        '--color-brand-primary': 'oklch(0.75 0.14 45)',
        '--color-surface-bg-base': 'oklch(0.15 0.02 80)',
        '--evil-prop': 'ignored',
      },
    })
    expect(props.get('--color-brand-primary')).toBe('oklch(0.75 0.14 45)')
    expect(props.get('--color-surface-bg-base')).toBe('oklch(0.15 0.02 80)')
    expect(props.has('--evil-prop')).toBe(false)

    // Subsequent theme_vars prunes removed vars
    fake.receive({
      t: 'theme_vars',
      vars: { '--color-brand-primary': 'oklch(0.8 0.15 160)' },
    })
    expect(props.get('--color-brand-primary')).toBe('oklch(0.8 0.15 160)')
    expect(props.has('--color-surface-bg-base')).toBe(false)

    // clear_theme restores clean state
    fake.receive({ t: 'clear_theme' })
    expect(props.size).toBe(0)

    // cleanup also clears active overrides
    fake.receive({
      t: 'theme_vars',
      vars: { '--color-brand-primary': 'oklch(0.7 0.1 200)' },
    })
    expect(props.size).toBe(1)
    dispose()
    expect(props.size).toBe(0)
  })

  test('advertises optional app-bundled deck KDL and controlShape metadata on connect and get', () => {
    const host = createEditorHost()
    host.register([
      numberField({
        id: 'rhythm.dirX',
        controlShape: 'knob',
        centerDetent: true,
        constraints: { min: -1, max: 1, step: 0.05 },
        initial: 0,
      }),
    ])
    const fake = fakeTransport({ open: true })
    const dispose = installLink(host, {
      transport: fake.transport,
      app: 'vp-app',
      deck: {
        kdl: 'deck "vp-app" { page "main" { knob "dir_x" bind="rhythm.dirX" detent=#true } }',
        luau: 'return { apply = function() return nil end }',
      },
    })

    expect(kinds(fake.sent)).toContain('deck')
    const fieldsMsg = fake.sent.find((m) => m.t === 'fields')
    expect(fieldsMsg && fieldsMsg.t === 'fields' ? fieldsMsg.fields[0]?.controlShape : null).toBe(
      'knob',
    )
    expect(fieldsMsg && fieldsMsg.t === 'fields' ? fieldsMsg.fields[0]?.centerDetent : null).toBe(
      true,
    )
    dispose()
  })
})

describe('defaults', () => {
  test('the URL is fixed so surfaces need no configuration', () => {
    expect(DEFAULT_LINK_URL).toBe('ws://127.0.0.1:32000/link')
  })
})
