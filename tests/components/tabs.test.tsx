import { type JSX, render } from '@solidjs/web'
import { createSignal, flush, onCleanup } from 'solid-js'
import { afterEach, expect, test } from 'vitest'
import {
  CUPinnableTabBar,
  type CUPinnableTabItem,
  CUTab,
  CUTabList,
  CUTabPanel,
  CUTabs,
  createPinnableTabState,
} from '../../packages/core/src/controls'

const cleanups: Array<() => void> = []

afterEach(() => {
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

test('CUTabs (Compound) は WAI-ARIA ID 自動結線・矢印/Home/End キー移動（disabled スキップ）を行う', () => {
  const changes: string[] = []
  const container = mount(() => (
    <CUTabs defaultValue="overview" variant="pill" size="s" onValueChange={(v) => changes.push(v)}>
      <CUTabList aria-label="設定セクション">
        <CUTab value="overview" badge={<span>3</span>}>
          Overview
        </CUTab>
        <CUTab value="locked" disabled>
          Locked
        </CUTab>
        <CUTab value="tokens / space">Tokens</CUTab>
      </CUTabList>
      <CUTabPanel value="overview">Overview body</CUTabPanel>
      <CUTabPanel value="locked">Locked body</CUTabPanel>
      <CUTabPanel value="tokens / space">Tokens body</CUTabPanel>
    </CUTabs>
  ))
  flush()

  const root = container.querySelector('.creo-tabs') as HTMLElement
  expect(root.getAttribute('data-variant')).toBe('pill')
  expect(root.getAttribute('data-size')).toBe('s')

  const tabs = Array.from(container.querySelectorAll<HTMLButtonElement>('[role="tab"]'))
  const panels = Array.from(container.querySelectorAll<HTMLElement>('[role="tabpanel"]'))
  expect(tabs.length).toBe(3)
  expect(panels.length).toBe(3)

  // Whitespace / slash value still produces valid whitespace-free IDREF tokens
  expect(tabs[2]!.id).not.toContain(' ')
  expect(tabs[2]!.getAttribute('aria-controls')).toBe(panels[2]!.id)
  expect(panels[2]!.getAttribute('aria-labelledby')).toBe(tabs[2]!.id)

  // Initial selection & roving tabindex
  expect(tabs[0]!.getAttribute('aria-selected')).toBe('true')
  expect(tabs[0]!.tabIndex).toBe(0)
  expect(tabs[1]!.tabIndex).toBe(-1)
  expect(tabs[2]!.tabIndex).toBe(-1)
  expect(panels[0]!.hidden).toBe(false)
  expect(panels[2]!.hidden).toBe(true)

  // ArrowRight skips disabled tab[1] and activates tab[2]
  tabs[0]!.focus()
  tabs[0]!.dispatchEvent(
    new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true, cancelable: true }),
  )
  flush()
  expect(document.activeElement).toBe(tabs[2])
  expect(tabs[2]!.getAttribute('aria-selected')).toBe('true')
  expect(tabs[2]!.tabIndex).toBe(0)
  expect(tabs[0]!.tabIndex).toBe(-1)
  expect(panels[2]!.hidden).toBe(false)
  expect(panels[0]!.hidden).toBe(true)
  expect(changes).toEqual(['tokens / space'])

  // ArrowRight wraps around to first enabled tab[0]
  tabs[2]!.dispatchEvent(
    new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true, cancelable: true }),
  )
  flush()
  expect(document.activeElement).toBe(tabs[0])
  expect(tabs[0]!.getAttribute('aria-selected')).toBe('true')

  // End jumps to last enabled tab[2], Home jumps back to first enabled tab[0]
  tabs[0]!.dispatchEvent(
    new KeyboardEvent('keydown', { key: 'End', bubbles: true, cancelable: true }),
  )
  flush()
  expect(document.activeElement).toBe(tabs[2])
  tabs[2]!.dispatchEvent(
    new KeyboardEvent('keydown', { key: 'Home', bubbles: true, cancelable: true }),
  )
  flush()
  expect(document.activeElement).toBe(tabs[0])
})

test('CUTabs は vertical 軸・manual 確定モード・入れ子 CUTabs 分離を正しく扱う', () => {
  const [selected, setSelected] = createSignal('general')
  const container = mount(() => (
    <CUTabs
      value={selected()}
      onValueChange={setSelected}
      orientation="vertical"
      activationMode="manual"
    >
      <CUTabList aria-label="外枠タブ">
        <CUTab value="general">General</CUTab>
        <CUTab value="advanced">Advanced</CUTab>
      </CUTabList>
      <CUTabPanel value="general">
        <CUTabs defaultValue="sub1">
          <CUTabList aria-label="内枠タブ">
            <CUTab value="sub1">Sub 1</CUTab>
            <CUTab value="sub2">Sub 2</CUTab>
          </CUTabList>
          <CUTabPanel value="sub1">Nested 1</CUTabPanel>
          <CUTabPanel value="sub2">Nested 2</CUTabPanel>
        </CUTabs>
      </CUTabPanel>
      <CUTabPanel value="advanced">Advanced panel</CUTabPanel>
    </CUTabs>
  ))
  flush()

  const outerRoot = container.firstElementChild as HTMLElement
  expect(outerRoot.getAttribute('data-orientation')).toBe('vertical')
  const outerList = outerRoot.firstElementChild as HTMLElement
  const outerTabs = Array.from(
    outerList.querySelectorAll<HTMLButtonElement>(':scope > [role="tab"]'),
  )

  // Manual mode: ArrowDown moves roving focus & tabindex=0 without changing selection
  outerTabs[0]!.focus()
  outerTabs[0]!.dispatchEvent(
    new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true, cancelable: true }),
  )
  flush()
  expect(document.activeElement).toBe(outerTabs[1])
  expect(selected()).toBe('general')
  expect(outerTabs[0]!.getAttribute('aria-selected')).toBe('true')
  expect(outerTabs[1]!.tabIndex).toBe(0)
  expect(outerTabs[0]!.tabIndex).toBe(-1)

  // Clicking (or browser Enter/Space click on <button>) commits selection
  outerTabs[1]!.click()
  flush()
  expect(selected()).toBe('advanced')
  expect(outerTabs[1]!.getAttribute('aria-selected')).toBe('true')

  // Nested CUTabs ArrowRight does NOT leak into or confuse outer CUTabs
  setSelected('general')
  flush()
  const innerTabs = Array.from(
    container.querySelectorAll<HTMLButtonElement>('[aria-label="内枠タブ"] [role="tab"]'),
  )
  innerTabs[0]!.focus()
  innerTabs[0]!.dispatchEvent(
    new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true, cancelable: true }),
  )
  flush()
  expect(innerTabs[1]!.getAttribute('aria-selected')).toBe('true')
  expect(selected()).toBe('general')
})

test('CUTabs は keep-mounted / lazy / unmount の 3 戦略と items 配列再生成での DOM 保持を満たす', () => {
  let lazyMounts = 0
  let lazyUnmounts = 0
  let transientMounts = 0
  let transientUnmounts = 0

  const LazyPanel = () => {
    lazyMounts++
    onCleanup(() => lazyUnmounts++)
    return <div data-testid="lazy-node">Lazy Loaded</div>
  }
  const TransientPanel = () => {
    transientMounts++
    onCleanup(() => transientUnmounts++)
    return <div data-testid="transient-node">Transient</div>
  }

  const [tick, setTick] = createSignal(0)
  const [active, setActive] = createSignal('keep')

  const container = mount(() => (
    <CUTabs
      value={active()}
      onValueChange={setActive}
      items={[
        {
          value: 'keep',
          label: `Keep (${tick()})`,
          mountMode: 'keep-mounted',
          content: () => <input aria-label="draft" />,
        },
        {
          value: 'lazy',
          label: 'Lazy',
          mountMode: 'lazy',
          content: () => <LazyPanel />,
        },
        {
          value: 'unmount',
          label: 'Unmount',
          mountMode: 'unmount',
          content: () => <TransientPanel />,
        },
      ]}
    />
  ))
  flush()

  const input = container.querySelector('input')!
  input.value = '編集中のメモ'
  expect(lazyMounts).toBe(0)
  expect(transientMounts).toBe(0)

  // Recreating items array on signal tick does NOT remount keep-mounted input
  setTick(1)
  flush()
  expect(container.querySelector('input')).toBe(input)
  expect(input.value).toBe('編集中のメモ')

  // Switching to lazy mounts it once; switching away keeps it mounted (hidden)
  setActive('lazy')
  flush()
  expect(lazyMounts).toBe(1)
  expect(lazyUnmounts).toBe(0)
  expect(container.querySelector('input')).toBe(input)

  // Switching to unmount mounts it; switching back to keep unmounts transient while lazy stays
  setActive('unmount')
  flush()
  expect(transientMounts).toBe(1)
  expect(lazyUnmounts).toBe(0)

  setActive('keep')
  flush()
  expect(transientUnmounts).toBe(1)
  expect(lazyMounts).toBe(1)
  expect(lazyUnmounts).toBe(0)
  expect(input.value).toBe('編集中のメモ')
})

test('CUPinnableTabBar は兄弟ボタン構造・ダブルクリックピン昇格・中クリック閉じる・DOM 保持を満たす', () => {
  const tabs = createPinnableTabState<string>({
    pinnedIDs: ['tokens.css', 'tabs.css'],
    previewID: 'README.md',
    activeID: 'README.md',
  })
  const [rev, setRev] = createSignal(0)

  const items = (): CUPinnableTabItem<string>[] =>
    tabs.orderedIDs().map((id) => ({
      id,
      title: id,
      subtitle: rev() > 0 ? 'edited' : undefined,
      isPinned: tabs.isPinned(id),
    }))

  const container = mount(() => (
    <CUPinnableTabBar
      listAriaLabel="開いているファイル"
      items={items()}
      activeID={tabs.activeID()}
      onSelect={tabs.focus}
      onTogglePin={tabs.togglePin}
      onPin={tabs.pin}
      onClose={tabs.close}
      leading={<span>Workspace</span>}
      trailing={<span>+</span>}
    />
  ))
  flush()

  // No nested <button> inside <button>
  expect(container.querySelectorAll('button button').length).toBe(0)

  const chips = Array.from(container.querySelectorAll<HTMLElement>('.creo-pinnable-tabs-chip'))
  expect(chips.length).toBe(3)
  expect(chips[2]!.getAttribute('data-pinned')).toBe('false')
  expect(chips[2]!.getAttribute('data-active')).toBe('true')

  const previewSelectBtn = chips[2]!.querySelector<HTMLButtonElement>('.creo-pinnable-tabs-select')!

  // Recreating item descriptors preserves the exact chip and select button DOM
  setRev(1)
  flush()
  expect(
    container
      .querySelectorAll('.creo-pinnable-tabs-chip')[2]!
      .querySelector('.creo-pinnable-tabs-select'),
  ).toBe(previewSelectBtn)

  // Double-clicking unpinned preview tab promotes it to pinned
  previewSelectBtn.dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))
  flush()
  expect(tabs.isPinned('README.md')).toBe(true)
  expect(tabs.previewID()).toBeNull()
  expect(chips[2]!.getAttribute('data-pinned')).toBe('true')

  // Keyboard ArrowLeft moves focus and activates left neighbor ('tabs.css')
  previewSelectBtn.focus()
  previewSelectBtn.dispatchEvent(
    new KeyboardEvent('keydown', { key: 'ArrowLeft', bubbles: true, cancelable: true }),
  )
  flush()
  expect(tabs.activeID()).toBe('tabs.css')

  // Middle-click (auxclick button=1) on 'tabs.css' select button closes it and falls back to right neighbor ('README.md')
  const secondSelectBtn = chips[1]!.querySelector<HTMLButtonElement>('.creo-pinnable-tabs-select')!
  secondSelectBtn.dispatchEvent(
    new MouseEvent('auxclick', { button: 1, bubbles: true, cancelable: true }),
  )
  flush()
  expect(tabs.orderedIDs()).toEqual(['tokens.css', 'README.md'])
  expect(tabs.activeID()).toBe('README.md')
})
