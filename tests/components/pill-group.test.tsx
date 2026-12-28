import { type JSX, render } from '@solidjs/web'
import { createSignal, For, flush } from 'solid-js'
import { afterEach, expect, test, vi } from 'vitest'
import {
  CUPillGroup,
  CUPillItem,
  CUPillRail,
  type CUPillRailSpec,
} from '../../packages/core/src/controls'

const cleanups: Array<() => void> = []

afterEach(() => {
  vi.useRealTimers()
  for (const cleanup of cleanups.splice(0).reverse()) cleanup()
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

test('CUPillGroup (multi-rail groups) はレール横断でキーボード移動・ラベル展開・3拍一時カーソル再トリガー・null 解除を行う', () => {
  const history: Array<string | null> = []
  const groups: readonly CUPillRailSpec[] = [
    {
      id: 'flow',
      ariaLabel: 'Main Flow',
      items: [
        { value: 'atlas', label: 'Atlas', icon: <span>M</span> },
        { value: 'stream', label: 'Stream', icon: <span>S</span> },
        { value: 'locked', label: 'Locked', icon: <span>L</span>, disabled: true },
      ],
    },
    {
      id: 'views',
      ariaLabel: 'Shortcuts',
      subtle: true,
      items: [
        { value: 'actions', label: 'Actions', icon: <span>A</span> },
        { value: 'orbit', label: 'Orbit', ariaLabel: 'Orbit View', icon: <span>O</span> },
      ],
    },
  ]

  const container = mount(() => (
    <CUPillGroup
      groups={groups}
      defaultValue="stream"
      allowDeselect
      onValueChange={(v) => history.push(v)}
      aria-label="HUD Navigation"
    />
  ))
  flush()

  const root = container.querySelector('.creo-pill-group') as HTMLElement
  expect(root.getAttribute('data-tone')).toBe('brand')
  expect(root.getAttribute('data-label-display')).toBe('active')

  const rails = container.querySelectorAll('.creo-pill-group-rail')
  expect(rails.length).toBe(2)
  expect(rails[1]?.getAttribute('data-subtle')).toBe('true')

  const buttons = Array.from(container.querySelectorAll<HTMLButtonElement>('.creo-pill-group-item'))
  expect(buttons.length).toBe(5)

  // Active item ("stream") expands label; inactive items with icons collapse to icon-only with tooltip
  expect(buttons[1]!.getAttribute('data-active')).toBe('true')
  expect(buttons[1]!.getAttribute('data-icon-only')).toBe('false')
  expect(buttons[1]!.getAttribute('data-tooltip')).toBeNull()
  expect(buttons[0]!.getAttribute('data-icon-only')).toBe('true')
  expect(buttons[0]!.getAttribute('data-tooltip')).toBe('Atlas')
  expect(buttons[4]!.getAttribute('data-tooltip')).toBe('Orbit View')

  // Pointer click does NOT leave a lingering keyboard focus ring
  buttons[0]!.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }))
  buttons[0]!.click()
  flush()
  expect(history).toEqual(['atlas'])
  expect(buttons[0]!.getAttribute('data-kbd-focus')).toBeNull()

  // ArrowRight from "atlas" -> "stream", then skips disabled "locked" and crosses into 2nd rail "actions"!
  buttons[0]!.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }))
  flush()
  expect(history).toEqual(['atlas', 'stream'])
  expect(buttons[1]!.getAttribute('data-kbd-focus')).toBe('true')
  const firstPulse = buttons[1]!.getAttribute('data-cursor-pulse')
  expect(firstPulse === 'a' || firstPulse === 'b').toBe(true)

  buttons[1]!.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true }))
  flush()
  expect(history).toEqual(['atlas', 'stream', 'actions'])
  expect(buttons[1]!.getAttribute('data-kbd-focus')).toBeNull()
  expect(buttons[3]!.getAttribute('data-kbd-focus')).toBe('true')
  expect(buttons[3]!.getAttribute('data-cursor-pulse')).not.toBe(firstPulse)

  // ArrowUp also navigates backward across rails and re-triggers the 3-beat cursor pulse
  buttons[3]!.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowUp', bubbles: true }))
  flush()
  expect(history).toEqual(['atlas', 'stream', 'actions', 'stream'])
  expect(buttons[1]!.getAttribute('data-kbd-focus')).toBe('true')

  buttons[1]!.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }))
  flush()
  expect(history).toEqual(['atlas', 'stream', 'actions', 'stream', 'actions'])

  // When 3-beat CSS animation finishes, temporary cursor attribute clears automatically
  const animEnd = new Event('animationend', { bubbles: true }) as AnimationEvent
  Object.defineProperty(animEnd, 'animationName', { value: 'creo-pill-group-cursor-a' })
  buttons[3]!.dispatchEvent(animEnd)
  flush()
  expect(buttons[3]!.getAttribute('data-kbd-focus')).toBeNull()

  // allowDeselect: clicking the active item ("actions") again clears selection to null & hides indicator,
  // while keeping roving tabindex="0" on the focused "actions" button even after 3-beat cursor ends!
  buttons[3]!.focus()
  buttons[3]!.click()
  flush()
  expect(history).toEqual(['atlas', 'stream', 'actions', 'stream', 'actions', null])
  const indicator = container.querySelector('.creo-pill-group-indicator') as HTMLElement
  expect(indicator.getAttribute('data-visible')).toBe('false')
  expect(buttons[3]!.getAttribute('tabindex')).toBe('0')
  expect(buttons[0]!.getAttribute('tabindex')).toBe('-1')
})

test('CUPillGroup (Compound) は 42% 時点での遅延インク反転・surface トーン・常時ラベル表示をサポートする', () => {
  vi.useFakeTimers()
  const [val, setVal] = createSignal<string | null>('one')

  const container = mount(() => (
    <CUPillGroup
      value={val()}
      onValueChange={setVal}
      tone="surface"
      size="l"
      labelDisplay="always"
      aria-label="View Switcher"
    >
      <CUPillRail aria-label="Primary">
        <CUPillItem value="one" icon={<span>1</span>}>
          One
        </CUPillItem>
        <CUPillItem value="two" icon={<span>2</span>}>
          Two
        </CUPillItem>
      </CUPillRail>
    </CUPillGroup>
  ))
  flush()

  const root = container.querySelector('.creo-pill-group') as HTMLElement
  expect(root.getAttribute('data-tone')).toBe('surface')
  expect(root.getAttribute('data-size')).toBe('l')
  expect(root.getAttribute('data-label-display')).toBe('always')

  const buttons = Array.from(container.querySelectorAll<HTMLButtonElement>('.creo-pill-group-item'))
  expect(buttons[0]!.getAttribute('data-icon-only')).toBe('false')
  expect(buttons[1]!.getAttribute('data-icon-only')).toBe('false')
  expect(buttons[0]!.getAttribute('data-ink')).toBe('active')

  // Click second item: data-active flips immediately, data-ink waits ~118ms (42% of 280ms)
  buttons[1]!.click()
  flush()
  expect(buttons[1]!.getAttribute('data-active')).toBe('true')
  expect(buttons[1]!.getAttribute('data-ink')).toBe('normal')

  vi.advanceTimersByTime(125)
  flush()
  expect(buttons[1]!.getAttribute('data-ink')).toBe('active')
})

test('CUPillGroup はインライン配列再生成でも button DOM を保持し、選択項目削除時にインジケータを隠し、JSX ラベルのアクセシブル名を維持する', () => {
  const [items, setItems] = createSignal([
    { value: 'alpha', label: <span>Alpha JSX</span>, icon: <span>A</span> },
    { value: 'beta', label: 'Beta', icon: <span>B</span> },
  ])
  const [selected, setSelected] = createSignal<string | null>('beta')

  const container = mount(() => (
    <CUPillGroup
      items={items()}
      value={selected()}
      onValueChange={setSelected}
      aria-label="Dynamic Pills"
    />
  ))
  flush()

  const root = container.querySelector('.creo-pill-group') as HTMLElement
  expect(root.getAttribute('data-pill-managed')).toBe('true')

  const beforeBtn = container.querySelectorAll<HTMLButtonElement>('.creo-pill-group-item')[0]!
  // JSX label without explicit ariaLabel must NOT hide its inner text from screen readers
  const jsxLabelSpan = beforeBtn.querySelector('.creo-pill-group-label')!
  expect(jsxLabelSpan.getAttribute('aria-hidden')).toBeNull()

  // Re-creating items array with same string values preserves exact button DOM identity
  setItems([
    { value: 'alpha', label: <span>Alpha Updated</span>, icon: <span>A</span> },
    { value: 'beta', label: 'Beta Updated', icon: <span>B</span> },
  ])
  flush()
  const afterBtn = container.querySelectorAll<HTMLButtonElement>('.creo-pill-group-item')[0]!
  expect(afterBtn).toBe(beforeBtn)

  // Removing currently selected item ("beta") cleanly hides indicator (`data-visible="false"`) instead of leaving a ghost pill
  const indicator = container.querySelector('.creo-pill-group-indicator') as HTMLElement
  expect(indicator.getAttribute('data-visible')).toBe('true')
  setItems([{ value: 'alpha', label: <span>Alpha Updated</span>, icon: <span>A</span> }])
  flush()
  expect(indicator.getAttribute('data-visible')).toBe('false')

  // Emptying items completely (`items={[]}`) also keeps `data-visible="false"` (no ghost pill)
  setItems([])
  flush()
  expect(indicator.getAttribute('data-visible')).toBe('false')

  // Selecting an unmounted value ("gamma") first, then adding "gamma" to `items`, restores BOTH indicator visibility and active ink!
  setSelected('gamma')
  flush()
  expect(indicator.getAttribute('data-visible')).toBe('false')
  setItems([
    { value: 'alpha', label: <span>Alpha Updated</span>, icon: <span>A</span> },
    { value: 'gamma', label: 'Gamma', icon: <span>G</span> },
  ])
  flush()
  const gammaBtn = container.querySelectorAll<HTMLButtonElement>('.creo-pill-group-item')[1]!
  expect(indicator.getAttribute('data-visible')).toBe('true')
  expect(gammaBtn.getAttribute('data-active')).toBe('true')
  expect(gammaBtn.getAttribute('data-ink')).toBe('active')
})

test('CUPillGroup (Compound <For>) は等幅項目の DOM 並び順入れ替え時も MutationObserver で再計測・roving 先頭更新を行う', async () => {
  const [order, setOrder] = createSignal<readonly string[]>(['first', 'second'])

  const container = mount(() => (
    <CUPillGroup defaultValue={null} allowDeselect labelDisplay="always" aria-label="Reorderable">
      <CUPillRail aria-label="Primary">
        <For each={order()}>{(id) => <CUPillItem value={id}>{id}</CUPillItem>}</For>
      </CUPillRail>
    </CUPillGroup>
  ))
  flush()

  let btns = Array.from(container.querySelectorAll<HTMLButtonElement>('.creo-pill-group-item'))
  expect(btns[0]!.textContent).toBe('first')
  expect(btns[0]!.getAttribute('tabindex')).toBe('0')
  expect(btns[1]!.getAttribute('tabindex')).toBe('-1')

  // Swap order with reused keyed <For> DOM nodes while unselected (`value === null`)
  setOrder(['second', 'first'])
  flush()
  await Promise.resolve()
  flush()

  btns = Array.from(container.querySelectorAll<HTMLButtonElement>('.creo-pill-group-item'))
  expect(btns[0]!.textContent).toBe('second')
  expect(btns[0]!.getAttribute('tabindex')).toBe('0')
  expect(btns[1]!.getAttribute('tabindex')).toBe('-1')
})
