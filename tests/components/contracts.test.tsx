import { type JSX, render } from '@solidjs/web'
import { createSignal, flush, onCleanup } from 'solid-js'
import { afterEach, beforeEach, expect, test } from 'vitest'
import { CUButton } from '../../packages/core/src/controls'
import {
  bind,
  boolean,
  EditorHostProvider,
  ephemeralTarget,
  useEditorHost,
} from '../../packages/editor-host/src'
import { CreoIcon, SHARED } from '../../packages/icons/src'
import type { ResolvedMap } from '../../packages/layout/src'
import { PaneStage } from '../../packages/layout/src/solid'
import { useVision, VisionProvider, type VisionSource } from '../../packages/vision/src'

const cleanups: Array<() => void> = []
let originalStyle: string

beforeEach(() => {
  originalStyle = document.documentElement.style.cssText
})

afterEach(() => {
  for (const cleanup of cleanups.splice(0).reverse()) cleanup()
  document.documentElement.style.cssText = originalStyle
})

function mount(component: () => JSX.Element): HTMLDivElement {
  const container = document.createElement('div')
  document.body.append(container)
  const dispose = render(component, container)
  cleanups.push(() => {
    dispose()
    container.remove()
  })
  return container
}

test('Button は consumer の signal 変更を同じ DOM の属性と操作へ反映する', () => {
  const [loading, setLoading] = createSignal(false)
  let clicks = 0
  const container = mount(() => (
    <CUButton loading={loading()} onClick={() => clicks++}>
      保存
    </CUButton>
  ))
  const button = container.querySelector('button')!
  expect(button.type).toBe('button')
  button.click()
  expect(clicks).toBe(1)

  setLoading(true)
  flush()
  expect(container.querySelector('button')).toBe(button)
  expect(button.disabled).toBe(true)
  expect(button.getAttribute('aria-busy')).toBe('true')
  button.click()
  expect(clicks).toBe(1)

  setLoading(false)
  flush()
  expect(button.disabled).toBe(false)
  button.click()
  expect(clicks).toBe(2)
})

test('CUButton (R08) は href / polymorphic 指定時の属性型と disabled・loading 発火ガードを保つ', () => {
  const [disabled, setDisabled] = createSignal(true)
  let linkClicks = 0
  let anchorRef: HTMLAnchorElement | undefined

  interface CustomLinkProps {
    to: string
    exact?: boolean
    class?: string
    'aria-disabled'?: 'true' | 'false'
    tabindex?: number | string
    onClick?: (e: MouseEvent) => void
    onKeyDown?: (e: KeyboardEvent) => void
    children?: JSX.Element
  }
  const CustomLink = (props: CustomLinkProps) => (
    <a
      href={props.to}
      data-exact={props.exact ? 'true' : undefined}
      class={props.class}
      aria-disabled={props['aria-disabled']}
      tabindex={props.tabindex}
      onClick={props.onClick}
      onKeyDown={props.onKeyDown}
    >
      {props.children}
    </a>
  )

  const container = mount(() => (
    <div>
      <CUButton
        href="/docs"
        target="_blank"
        rel="noreferrer"
        ref={anchorRef}
        disabled={disabled()}
        onClick={() => linkClicks++}
      >
        Docs
      </CUButton>
      <CUButton
        as={CustomLink}
        to="/custom"
        exact
        disabled={disabled()}
        onClick={() => linkClicks++}
      >
        Custom
      </CUButton>
    </div>
  ))

  const [anchor, custom] = Array.from(container.querySelectorAll('a'))
  expect(anchorRef).toBe(anchor)
  expect(anchor.getAttribute('target')).toBe('_blank')
  expect(anchor.getAttribute('aria-disabled')).toBe('true')
  expect(anchor.getAttribute('href')).toBeNull()
  expect(anchor.tabIndex).toBe(-1)
  expect(custom.getAttribute('data-exact')).toBe('true')
  expect(custom.getAttribute('aria-disabled')).toBe('true')

  // Disabled state suppresses both click and keyboard Enter/Space activation
  const clickEv = new MouseEvent('click', { bubbles: true, cancelable: true })
  anchor.dispatchEvent(clickEv)
  expect(clickEv.defaultPrevented).toBe(true)
  expect(linkClicks).toBe(0)

  const enterEv = new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true })
  custom.dispatchEvent(enterEv)
  expect(enterEv.defaultPrevented).toBe(true)
  expect(linkClicks).toBe(0)

  // Re-enabling restores href, normal tab order, and click handler execution
  setDisabled(false)
  flush()
  expect(anchor.getAttribute('href')).toBe('/docs')
  expect(anchor.getAttribute('aria-disabled')).toBeNull()
  const activeClick = new MouseEvent('click', { bubbles: true, cancelable: true })
  anchor.addEventListener('click', (e) => e.preventDefault(), { once: true })
  anchor.dispatchEvent(activeClick)
  expect(linkClicks).toBe(1)
})

test('CreoIcon (R19) は標準 HTML / ARIA 属性と ref を転送し decorative 既定と accessible name を切り替える', () => {
  let iconEl: HTMLElement | undefined
  const [label, setLabel] = createSignal<string | undefined>(undefined)

  const container = mount(() => (
    <CreoIcon
      ref={iconEl}
      name={SHARED.star}
      size={20}
      id="fav-icon"
      data-testid="star-icon"
      aria-label={label()}
    />
  ))

  const el = container.querySelector('iconify-icon') as HTMLElement
  expect(iconEl).toBe(el)
  expect(el.id).toBe('fav-icon')
  expect(el.getAttribute('data-testid')).toBe('star-icon')
  // Decorative by default when no accessible name is supplied
  expect(el.getAttribute('aria-hidden')).toBe('true')
  expect(el.getAttribute('role')).toBeNull()

  // Providing an accessible name exposes role="img" and drops aria-hidden
  setLabel('お気に入り')
  flush()
  expect(el.getAttribute('aria-label')).toBe('お気に入り')
  expect(el.getAttribute('aria-hidden')).toBeNull()
  expect(el.getAttribute('role')).toBe('img')
})

test('Provider 内の binding が Target・Host・DOM を更新し、unmount で field を解除する', () => {
  const target = ephemeralTarget('contract.enabled', false)
  let readHostValue: () => unknown = () => undefined
  let registered: () => boolean = () => false
  const Control = () => {
    const host = useEditorHost()
    const value = bind({
      target,
      control: boolean(),
      placement: { label: 'Enabled', semantic: 'global' },
    })
    readHostValue = () => host.getValue(target.id)
    registered = () => host.fields().some((field) => field.id === target.id)
    return (
      <button type="button" onClick={() => value.set(!value())}>
        {String(value())}
      </button>
    )
  }
  const [visible, setVisible] = createSignal(true)
  const container = mount(() => (
    <EditorHostProvider config={{ discoverComponents: false, exposeConsole: false }}>
      {visible() && <Control />}
    </EditorHostProvider>
  ))
  const button = container.querySelector('button')!
  expect(button.textContent).toBe('false')
  button.click()
  flush()
  expect(target.get()).toBe(true)
  expect(readHostValue()).toBe(true)
  expect(button.textContent).toBe('true')

  setVisible(false)
  flush()
  expect(registered()).toBe(false)
  expect(container.querySelector('button')).toBeNull()
})

test('PaneStage (R10) は panes 配列再生成・非表示 inert・float 入力保護・pointercancel を扱う', () => {
  const shown: ResolvedMap = {
    terminal: { rect: { x: 0.1, y: 0.1, w: 0.5, h: 0.5 }, attention: 1, floating: true },
  }
  const [panes, setPanes] = createSignal([{ id: 'terminal' }])
  const [resolved, setResolved] = createSignal<ResolvedMap>(shown)
  const moves: Array<{ x: number; y: number }> = []
  let mounts = 0
  let unmounts = 0

  const Pane = () => {
    mounts++
    onCleanup(() => unmounts++)
    return (
      <div>
        <div data-testid="surface">Header</div>
        <input aria-label="terminal" />
      </div>
    )
  }

  const container = mount(() => (
    <PaneStage
      panes={panes()}
      resolved={resolved()}
      onFloatMove={(_id, pos) => moves.push(pos)}
      renderPane={() => <Pane />}
    />
  ))

  const stage = container.firstElementChild as HTMLElement
  stage.getBoundingClientRect = () =>
    ({
      left: 0,
      top: 0,
      width: 200,
      height: 100,
      right: 200,
      bottom: 100,
      x: 0,
      y: 0,
      toJSON: () => ({}),
    }) as DOMRect

  const host = container.querySelector('[data-pane-id="terminal"]') as HTMLElement
  const input = container.querySelector('input')!
  const surface = container.querySelector('[data-testid="surface"]') as HTMLElement
  input.value = '作業中の入力'

  // 1) Recreating PaneRef objects with the same id preserves mounted DOM
  setPanes([{ id: 'terminal' }])
  flush()
  expect(container.querySelector('input')).toBe(input)
  expect(mounts).toBe(1)
  expect(unmounts).toBe(0)

  // 2) Pointerdown on input inside floating pane is NOT hijacked by float drag
  const inputDown = new PointerEvent('pointerdown', {
    bubbles: true,
    cancelable: true,
    button: 0,
    clientX: 40,
    clientY: 30,
  })
  input.dispatchEvent(inputDown)
  expect(inputDown.defaultPrevented).toBe(false)

  // 3) Pointerdown on non-interactive area starts float drag, and pointercancel tears it down
  const dragDown = new PointerEvent('pointerdown', {
    bubbles: true,
    cancelable: true,
    button: 0,
    clientX: 40,
    clientY: 20,
  })
  surface.dispatchEvent(dragDown)
  expect(dragDown.defaultPrevented).toBe(true)
  window.dispatchEvent(new PointerEvent('pointermove', { clientX: 80, clientY: 40 }))
  expect(moves.length).toBe(1)
  window.dispatchEvent(new PointerEvent('pointercancel'))
  window.dispatchEvent(new PointerEvent('pointermove', { clientX: 120, clientY: 60 }))
  expect(moves.length).toBe(1)

  // 4) Hiding pane sets `inert` and blurs focused descendant; showing removes `inert`
  input.focus()
  expect(document.activeElement).toBe(input)
  setResolved({})
  flush()
  expect(host.hasAttribute('inert')).toBe(true)
  expect(document.activeElement).not.toBe(input)

  setResolved(shown)
  flush()
  expect(host.hasAttribute('inert')).toBe(false)
  expect(input.value).toBe('作業中の入力')
  expect(mounts).toBe(1)
  expect(unmounts).toBe(0)
})

test('VisionProvider (R17) は遅い start 中の stop/unmount でカメラを確実に解放しエラー種別を区別する', async () => {
  let startCalls = 0
  let stopCalls = 0
  let running = false
  let resolvePending: (() => void) | null = null
  let rejectPending: ((err: Error) => void) | null = null

  const deferredSource: VisionSource = {
    start() {
      startCalls++
      return new Promise<void>((resolve, reject) => {
        resolvePending = () => {
          running = true
          resolve()
        }
        rejectPending = reject
      })
    },
    stop() {
      stopCalls++
      running = false
    },
    on() {
      return () => {}
    },
    isRunning() {
      return running
    },
  }

  let api!: ReturnType<typeof useVision>
  const Probe = () => {
    api = useVision()
    return <span />
  }

  const [mounted, setMounted] = createSignal(true)
  mount(() => (
    <>
      {mounted() && (
        <VisionProvider source={deferredSource}>
          <Probe />
        </VisionProvider>
      )}
    </>
  ))
  flush()

  // 1) Duplicate concurrent start() shares one in-flight call; stop() mid-flight cancels & stops on resolve
  const p1 = api.start()
  const p2 = api.start()
  flush()
  expect(startCalls).toBe(1)
  expect(api.state().permission).toBe('pending')

  api.stop()
  flush()
  expect(stopCalls).toBe(1)
  resolvePending!()
  await Promise.all([p1, p2])
  flush()
  expect(running).toBe(false)
  expect(stopCalls).toBe(2)
  expect(api.state().enabled).toBe(false)

  // 2) Runtime / model network failure does NOT misclassify as camera permission 'denied'
  const pErr = api.start()
  rejectPending!(new Error('Failed to fetch hand_landmarker.task'))
  await pErr
  flush()
  expect(api.state().permission).toBe('unknown')
  expect(api.state().errorKind).toBe('runtime')

  // 3) Actual permission error sets permission: 'denied' and errorKind: 'permission'
  const pPerm = api.start()
  const denied = new Error('Permission denied by user')
  denied.name = 'NotAllowedError'
  rejectPending!(denied)
  await pPerm
  flush()
  expect(api.state().permission).toBe('denied')
  expect(api.state().errorKind).toBe('permission')

  // 4) Unmounting while start() is pending stops the source when start() settles
  const stopsBeforeUnmount = stopCalls
  const pUnmount = api.start()
  setMounted(false)
  flush()
  resolvePending!()
  await pUnmount
  expect(running).toBe(false)
  expect(stopCalls).toBeGreaterThanOrEqual(stopsBeforeUnmount + 2)
})
