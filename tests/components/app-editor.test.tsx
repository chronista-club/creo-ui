// Action: mem_1ChsNosTLfPnoePjUn4KnC
import { type JSX, render } from '@solidjs/web'
import { flush, onCleanup } from 'solid-js'
import { afterEach, expect, test } from 'vitest'
import {
  type EditorHost,
  EditorHostProvider,
  EditorLayer,
  type EditorLayerProps,
  type LinkInbound,
  type LinkOutbound,
  type LinkTransport,
  LocaleProvider,
  useEditorHost,
  useEditorPicking,
} from '../../packages/editor-host/src'

const cleanups: Array<() => void> = []
afterEach(() => {
  for (const dispose of cleanups.splice(0).reverse()) dispose()
})

function createMemoryLink() {
  const sent: LinkOutbound[] = []
  const onOpen = new Set<() => void>()
  const onMsg = new Set<(text: string) => void>()
  const transport: LinkTransport = {
    send: (text) => sent.push(JSON.parse(text) as LinkOutbound),
    onOpen: (cb) => {
      onOpen.add(cb)
      return () => onOpen.delete(cb)
    },
    onMessage: (cb) => {
      onMsg.add(cb)
      return () => onMsg.delete(cb)
    },
    isOpen: () => true,
    close: () => {},
  }
  return {
    transport,
    sent,
    receive(msg: LinkInbound) {
      for (const cb of onMsg) cb(JSON.stringify(msg))
    },
  }
}

function mount(layerProps: EditorLayerProps = {}, discoverComponents = false) {
  let host!: EditorHost
  let picking!: ReturnType<typeof useEditorPicking>
  let clicks = 0
  const link = createMemoryLink()

  const Fixture = (): JSX.Element => {
    host = useEditorHost()
    picking = useEditorPicking()
    onCleanup(
      host.register([
        {
          id: 'sidebar.size',
          label: 'Sidebar の文字',
          type: 'number',
          initial: 14,
          semantic: 'tool',
          group: 'Sidebar',
          constraints: { min: 10, max: 24 },
        },
      ]),
    )
    return (
      <>
        <button
          type="button"
          class="creo-btn"
          data-editor-fields="sidebar.size"
          data-editor-selectable-id="Sidebar"
          onClick={() => clicks++}
        >
          通常操作
        </button>
        <div class="creo-card" data-testid="target-card">
          カード
        </div>
        <EditorLayer {...layerProps} />
      </>
    )
  }

  const container = document.createElement('div')
  document.body.append(container)
  const style = document.documentElement.style.cssText
  const dispose = render(
    () => (
      <LocaleProvider initial="ja">
        <EditorHostProvider
          config={{
            initialMode: 'on',
            exposeConsole: false,
            discoverComponents,
            link: { app: 'VP', surface: 'vp-test', transport: link.transport },
          }}
        >
          <Fixture />
        </EditorHostProvider>
      </LocaleProvider>
    ),
    container,
  )
  flush()
  cleanups.push(() => {
    dispose()
    container.remove()
    document.documentElement.style.cssText = style
  })
  return {
    host,
    picking,
    link,
    clicks: () => clicks,
    content: container.querySelector('button')!,
  }
}

test('EditorLayer renders headless selection overlay with zero inline Web panel DOM', () => {
  const { host } = mount({ appName: 'Vantage Point' })
  expect(host.mode()).toBe('on')
  expect(document.querySelector('[data-editor-layer]')).not.toBeNull()
  expect(document.querySelector('[data-editor-panel]')).toBeNull()
})

test('remote pick over Editor Link captures one selection, draws active outline, and restores app clicks', () => {
  const fixture = mount()
  fixture.content.click()
  flush()
  expect(fixture.clicks()).toBe(1)

  fixture.link.receive({ t: 'pick', active: true })
  flush()
  expect(fixture.picking.active()).toBe(true)

  fixture.content.click()
  flush()
  expect(fixture.clicks()).toBe(1)
  expect(fixture.picking.active()).toBe(false)
  expect(fixture.host.selection()?.targetId).toBe('Sidebar')
  expect(document.querySelector('[data-editor-outline="active"]')).not.toBeNull()
  expect(document.querySelector('[data-editor-layer]')?.textContent).toContain('Sidebar')

  fixture.content.click()
  flush()
  expect(fixture.clicks()).toBe(2)
})

test('Escape cancels picking first, then clears selection, then exits Editor Mode', () => {
  const { host, picking } = mount()
  picking.toggle()
  flush()
  expect(picking.active()).toBe(true)

  window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }))
  flush()
  expect(picking.active()).toBe(false)
  expect(host.mode()).toBe('on')

  window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }))
  flush()
  expect(host.mode()).toBe('off')
})

test('remote reset and select_node operate end-to-end and keep rect tracking synced across pick -> select_node', () => {
  const fixture = mount({}, true)
  const { host, link, content } = fixture
  const card = document.querySelector<HTMLElement>('[data-testid="target-card"]')!
  content.getBoundingClientRect = () => new DOMRect(10, 20, 100, 30)
  card.getBoundingClientRect = () => new DOMRect(50, 220, 240, 80)

  host.setValue('sidebar.size', 20)
  flush()
  expect(host.getValue('sidebar.size')).toBe(20)

  link.receive({ t: 'reset', id: 'sidebar.size' })
  flush()
  expect(host.getValue('sidebar.size')).toBe(14)

  // First select button via click-picking (sets observedElement = content in selection.ts)
  link.receive({ t: 'pick', active: true })
  flush()
  content.click()
  flush()
  expect(host.selection()?.rect.top).toBe(20)

  // Then switch selection remotely via select_node to card, and trigger window resize
  link.receive({ t: 'select_node', id: 'card' })
  flush()
  expect(host.selection()?.componentId).toBe('card')
  expect(host.selection()?.rect.top).toBe(220)

  card.getBoundingClientRect = () => new DOMRect(50, 260, 240, 96)
  window.dispatchEvent(new Event('resize'))
  flush()
  expect(host.selection()?.componentId).toBe('card')
  expect(host.selection()?.rect.top).toBe(260)
  expect(document.querySelector('[data-editor-outline="active"]')).not.toBeNull()
})
