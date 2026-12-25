import type { JSX } from '@solidjs/web'
import {
  type Accessor,
  createContext,
  createMemo,
  createSignal,
  createUniqueId,
  For,
  omit,
  onSettled,
  Show,
  untrack,
  useContext,
} from 'solid-js'
import {
  type CUTabsActivationMode,
  type CUTabsMountMode,
  type CUTabsOptions,
  type CUTabsOrientation,
  cuTabsAttrs,
} from './tabs-attrs'

export type {
  CUTabsActivationMode,
  CUTabsAttrs,
  CUTabsMountMode,
  CUTabsOptions,
  CUTabsOrientation,
  CUTabsSize,
  CUTabsVariant,
} from './tabs-attrs'

export interface CUTabItem {
  /** タブを一意に識別する値 */
  value: string
  /** タブ見出し */
  label: JSX.Element
  /** 見出し先頭のアイコン */
  icon?: JSX.Element
  /** 見出し末尾のバッジ／カウンタ */
  badge?: JSX.Element
  /** 非活性タブ（クリック・矢印キー移動をスキップ） */
  disabled?: boolean
  /** パネル毎の DOM 保持戦略上書き */
  mountMode?: CUTabsMountMode
  /** パネル本文（lazy / unmount で評価遅延したい場合は `() => JSX.Element` も可） */
  content?: JSX.Element | (() => JSX.Element)
}

interface RegisteredTab {
  readonly token: symbol
  readonly value: () => string
  readonly disabled: () => boolean
  readonly getEl: () => HTMLButtonElement | undefined
}

interface CUTabsContextValue {
  readonly activeValue: Accessor<string | undefined>
  readonly rovingTargetValue: Accessor<string | undefined>
  readonly orientation: Accessor<CUTabsOrientation>
  readonly activationMode: Accessor<CUTabsActivationMode>
  readonly mountMode: Accessor<CUTabsMountMode>
  readonly select: (value: string) => void
  readonly setFocusedValue: (value: string | undefined) => void
  readonly tabIdFor: (value: string) => string
  readonly panelIdFor: (value: string) => string
  readonly registerTab: (entry: RegisteredTab) => () => void
  readonly getOrderedEnabledTabs: () => RegisteredTab[]
}

const CUTabsContext = createContext<CUTabsContextValue | null>(null)

function useCUTabsContext(componentName: string): CUTabsContextValue {
  const ctx = useContext(CUTabsContext)
  if (!ctx) {
    throw new Error(`[creo-ui] <${componentName}> must be used inside <CUTabs>`)
  }
  return ctx
}

function invokeHandler<E extends Event>(handler: unknown, ev: E): void {
  if (typeof handler === 'function') {
    ;(handler as (e: E) => void)(ev)
  } else if (Array.isArray(handler) && typeof handler[0] === 'function') {
    ;(handler[0] as (data: unknown, e: E) => void)(handler[1], ev)
  }
}

export interface CUTabsProps
  extends CUTabsOptions,
    Omit<JSX.HTMLAttributes<HTMLDivElement>, 'onChange' | 'class'> {
  /** Controlled 時の選択中タブ値 */
  value?: string
  /** Uncontrolled 時の初期タブ値（省略時は最初の有効タブ） */
  defaultValue?: string
  /** 選択タブ変更時のコールバック */
  onValueChange?: (value: string) => void
  /** 矢印キー移動時に即時選択するか Enter/Space 確定にするか (default: `'automatic'`) */
  activationMode?: CUTabsActivationMode
  /** 非表示パネルの DOM 保持戦略 (default: `'keep-mounted'`) */
  mountMode?: CUTabsMountMode
  /** 1 タグでタブ一覧＋パネルを宣言する簡略記法（Compound 子要素と併用・単独どちらも可） */
  items?: readonly CUTabItem[]
  /** `items` 簡略記法使用時に内部の `<CUTabList>` へ渡す `aria-label` */
  listAriaLabel?: string
  /** `items` 簡略記法使用時に内部の `<CUTabList>` へ渡す `aria-labelledby` */
  listAriaLabelledBy?: string
  children?: JSX.Element
}

/**
 * `.creo-tabs` の SolidJS 2.0 コントロール。
 * Compound 構成（`<CUTabs>` + `<CUTabList>` + `<CUTab>` + `<CUTabPanel>`）と
 * `items` 配列の宣言的記法の両方をサポートし、WAI-ARIA ID 自動結線・roving `tabindex`・
 * 矢印／Home／End キーボード操作・パネル DOM 保持戦略を提供する。
 */
export function CUTabs(rawProps: CUTabsProps): JSX.Element {
  const rest = omit(
    rawProps,
    'variant',
    'size',
    'orientation',
    'class',
    'value',
    'defaultValue',
    'onValueChange',
    'activationMode',
    'mountMode',
    'items',
    'listAriaLabel',
    'listAriaLabelledBy',
    'children',
  )

  const baseId = createUniqueId()
  const valueSeq = new Map<string, number>()
  let seqCounter = 0
  const seqFor = (val: string): number => {
    let seq = valueSeq.get(val)
    if (seq === undefined) {
      seq = ++seqCounter
      valueSeq.set(val, seq)
    }
    return seq
  }

  const [uncontrolledValue, setUncontrolledValue] = createSignal<string | undefined>(undefined)
  const [focusedValue, setFocusedValue] = createSignal<string | undefined>(undefined)
  const [registeredTabs, setRegisteredTabs] = createSignal<readonly RegisteredTab[]>([])

  const getOrderedEnabledTabs = (): RegisteredTab[] => {
    const enabled = registeredTabs().filter((entry) => {
      const el = entry.getEl()
      return Boolean(el && !el.disabled && !entry.disabled())
    })
    return enabled.slice().sort((a, b) => {
      const elA = a.getEl()
      const elB = b.getEl()
      if (!elA || !elB || elA === elB) return 0
      return elA.compareDocumentPosition(elB) & Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1
    })
  }

  const firstEnabledRegisteredValue = createMemo<string | undefined>(() => {
    const first = registeredTabs().find((entry) => !entry.disabled())
    return first?.value()
  })

  const itemsByValue = createMemo(() => {
    const map = new Map<string, CUTabItem>()
    for (const item of rawProps.items ?? []) {
      if (!map.has(item.value)) {
        map.set(item.value, item)
      }
    }
    return map
  })

  const itemValues = createMemo<readonly string[]>(() => Array.from(itemsByValue().keys()), {
    equals: (a, b) => a.length === b.length && a.every((v, i) => v === b[i]),
  })

  const activeValue = createMemo<string | undefined>(() => {
    if (rawProps.value !== undefined) return rawProps.value
    const current = uncontrolledValue()
    if (current !== undefined) return current
    if (rawProps.defaultValue !== undefined) return rawProps.defaultValue
    const fromItems = rawProps.items?.find((item) => !item.disabled)?.value
    if (fromItems !== undefined) return fromItems
    return firstEnabledRegisteredValue()
  })

  const rovingTargetValue = createMemo<string | undefined>(() => {
    const enabledValues = registeredTabs()
      .filter((entry) => !entry.disabled())
      .map((entry) => entry.value())
    const focused = focusedValue()
    if (focused !== undefined && enabledValues.includes(focused)) {
      return focused
    }
    const active = activeValue()
    if (active !== undefined && enabledValues.includes(active)) {
      return active
    }
    if (enabledValues.length > 0) return enabledValues[0]
    return active
  })

  const select = (next: string): void => {
    const prev = activeValue()
    if (rawProps.value === undefined) {
      setUncontrolledValue(next)
    }
    if (prev !== next) {
      rawProps.onValueChange?.(next)
    }
  }

  const registerTab = (entry: RegisteredTab): (() => void) => {
    setRegisteredTabs((prev) => [...prev, entry])
    return () => {
      setRegisteredTabs((prev) => prev.filter((item) => item.token !== entry.token))
    }
  }

  const orientation = createMemo<CUTabsOrientation>(() => rawProps.orientation ?? 'horizontal')
  const activationMode = createMemo<CUTabsActivationMode>(
    () => rawProps.activationMode ?? 'automatic',
  )
  const mountMode = createMemo<CUTabsMountMode>(() => rawProps.mountMode ?? 'keep-mounted')
  const attrs = createMemo(() => cuTabsAttrs(rawProps))

  const ctx: CUTabsContextValue = {
    activeValue,
    rovingTargetValue,
    orientation,
    activationMode,
    mountMode,
    select,
    setFocusedValue,
    tabIdFor: (val) => `${baseId}-tab-${seqFor(val)}`,
    panelIdFor: (val) => `${baseId}-panel-${seqFor(val)}`,
    registerTab,
    getOrderedEnabledTabs,
  }

  return (
    <CUTabsContext value={ctx}>
      <div
        class={attrs().class}
        data-variant={attrs()['data-variant']}
        data-size={attrs()['data-size']}
        data-orientation={attrs()['data-orientation']}
        {...rest}
      >
        <Show when={itemValues().length > 0}>
          <CUTabList
            aria-label={rawProps.listAriaLabel}
            aria-labelledby={rawProps.listAriaLabelledBy}
          >
            <For each={itemValues()}>
              {(val) => {
                const item = () => itemsByValue().get(val)
                return (
                  <CUTab
                    value={val}
                    icon={item()?.icon}
                    badge={item()?.badge}
                    disabled={item()?.disabled}
                  >
                    {item()?.label}
                  </CUTab>
                )
              }}
            </For>
          </CUTabList>
          <For each={itemValues()}>
            {(val) => {
              const hasContent = createMemo(() => itemsByValue().get(val)?.content !== undefined)
              const panelMountMode = createMemo(() => itemsByValue().get(val)?.mountMode)
              const renderPanelBody = (): JSX.Element => {
                const current = untrack(() => itemsByValue().get(val)?.content)
                if (typeof current === 'function') {
                  return current()
                }
                return itemsByValue().get(val)?.content as JSX.Element
              }
              return (
                <Show when={hasContent()}>
                  <CUTabPanel value={val} mountMode={panelMountMode()}>
                    {renderPanelBody()}
                  </CUTabPanel>
                </Show>
              )
            }}
          </For>
        </Show>
        {rawProps.children}
      </div>
    </CUTabsContext>
  )
}

export interface CUTabListProps extends JSX.HTMLAttributes<HTMLDivElement> {
  children?: JSX.Element
}

/** `role="tablist"` コンテナ。矢印キー・Home・End の roving focus 移動を担う。 */
export function CUTabList(rawProps: CUTabListProps): JSX.Element {
  const ctx = useCUTabsContext('CUTabList')
  const rest = omit(rawProps, 'class', 'onKeyDown', 'onFocusOut', 'children')
  let listEl: HTMLDivElement | undefined

  const handleKeyDown = (ev: KeyboardEvent): void => {
    invokeHandler(rawProps.onKeyDown, ev)
    if (ev.defaultPrevented) return

    const tabs = ctx.getOrderedEnabledTabs()
    if (tabs.length === 0) return

    const currentIndex = tabs.findIndex((entry) => {
      const el = entry.getEl()
      return Boolean(el && (el === document.activeElement || el === ev.target))
    })
    if (currentIndex === -1) return

    const isVertical = ctx.orientation() === 'vertical'
    const nextKey = isVertical ? 'ArrowDown' : 'ArrowRight'
    const prevKey = isVertical ? 'ArrowUp' : 'ArrowLeft'

    let targetIndex = -1
    if (ev.key === nextKey) {
      targetIndex = (currentIndex + 1) % tabs.length
    } else if (ev.key === prevKey) {
      targetIndex = (currentIndex - 1 + tabs.length) % tabs.length
    } else if (ev.key === 'Home') {
      targetIndex = 0
    } else if (ev.key === 'End') {
      targetIndex = tabs.length - 1
    }

    if (targetIndex === -1) return
    ev.preventDefault()

    const target = tabs[targetIndex]
    if (!target) return
    const nextValue = target.value()
    ctx.setFocusedValue(nextValue)
    target.getEl()?.focus()
    if (ctx.activationMode() === 'automatic') {
      ctx.select(nextValue)
    }
  }

  const handleFocusOut = (ev: FocusEvent): void => {
    invokeHandler(rawProps.onFocusOut, ev)
    const nextTarget = ev.relatedTarget
    if (!listEl || !(nextTarget instanceof Node) || !listEl.contains(nextTarget)) {
      ctx.setFocusedValue(undefined)
    }
  }

  return (
    <div
      ref={(el) => {
        listEl = el
      }}
      role="tablist"
      aria-orientation={ctx.orientation()}
      class={rawProps.class ? `creo-tabs-list ${rawProps.class}` : 'creo-tabs-list'}
      onKeyDown={handleKeyDown}
      onFocusOut={handleFocusOut}
      {...rest}
    >
      {rawProps.children}
    </div>
  )
}

export interface CUTabProps extends Omit<JSX.ButtonHTMLAttributes<HTMLButtonElement>, 'value'> {
  /** 対応する `<CUTabPanel value="...">` と結線する識別子 */
  value: string
  /** 見出し先頭アイコン */
  icon?: JSX.Element
  /** 見出し末尾バッジ */
  badge?: JSX.Element
  children?: JSX.Element
}

/** `role="tab"` ボタン。選択状態・`aria-controls`・roving `tabindex` を自動管理する。 */
export function CUTab(rawProps: CUTabProps): JSX.Element {
  const ctx = useCUTabsContext('CUTab')
  const rest = omit(
    rawProps,
    'value',
    'icon',
    'badge',
    'class',
    'disabled',
    'id',
    'tabindex',
    'onClick',
    'onFocus',
    'children',
  )

  let buttonEl: HTMLButtonElement | undefined
  const token = Symbol('creo-tab')

  onSettled(() => {
    return ctx.registerTab({
      token,
      value: () => rawProps.value,
      disabled: () => Boolean(rawProps.disabled),
      getEl: () => buttonEl,
    })
  })

  const isSelected = createMemo(() => ctx.activeValue() === rawProps.value)
  const resolvedTabIndex = createMemo<number | string>(() => {
    if (typeof rawProps.tabindex === 'number' || typeof rawProps.tabindex === 'string') {
      return rawProps.tabindex
    }
    if (rawProps.disabled) return -1
    return ctx.rovingTargetValue() === rawProps.value ? 0 : -1
  })

  const handleClick = (ev: MouseEvent): void => {
    if (rawProps.disabled) {
      ev.preventDefault()
      return
    }
    invokeHandler(rawProps.onClick, ev)
    if (!ev.defaultPrevented) {
      ctx.setFocusedValue(rawProps.value)
      ctx.select(rawProps.value)
    }
  }

  const handleFocus = (ev: FocusEvent): void => {
    invokeHandler(rawProps.onFocus, ev)
    if (!rawProps.disabled) {
      ctx.setFocusedValue(rawProps.value)
    }
  }

  return (
    <button
      ref={(el) => {
        buttonEl = el
      }}
      type="button"
      role="tab"
      id={rawProps.id ?? ctx.tabIdFor(rawProps.value)}
      class={rawProps.class ? `creo-tabs-tab ${rawProps.class}` : 'creo-tabs-tab'}
      aria-selected={isSelected() ? 'true' : 'false'}
      aria-controls={ctx.panelIdFor(rawProps.value)}
      disabled={rawProps.disabled ? true : undefined}
      tabindex={resolvedTabIndex()}
      onClick={handleClick}
      onFocus={handleFocus}
      {...rest}
    >
      <Show when={rawProps.icon !== undefined}>
        <span class="creo-tabs-tab-icon" aria-hidden="true">
          {rawProps.icon}
        </span>
      </Show>
      {rawProps.children}
      <Show when={rawProps.badge !== undefined}>
        <span class="creo-tabs-tab-badge">{rawProps.badge}</span>
      </Show>
    </button>
  )
}

export interface CUTabPanelProps extends JSX.HTMLAttributes<HTMLDivElement> {
  /** 対応する `<CUTab value="...">` と結線する識別子 */
  value: string
  /** このパネル個別の DOM 保持戦略（省略時は親 `<CUTabs mountMode>` を継承） */
  mountMode?: CUTabsMountMode
  children?: JSX.Element
}

/** `role="tabpanel"` コンテナ。`keep-mounted` / `lazy` / `unmount` の 3 戦略に対応する。 */
export function CUTabPanel(rawProps: CUTabPanelProps): JSX.Element {
  const ctx = useCUTabsContext('CUTabPanel')
  const rest = omit(rawProps, 'value', 'mountMode', 'class', 'id', 'tabindex', 'hidden', 'children')

  const isSelected = createMemo(() => ctx.activeValue() === rawProps.value)
  const hasVisited = createMemo<boolean>((prev) => Boolean(prev) || isSelected())
  const effectiveMountMode = createMemo<CUTabsMountMode>(
    () => rawProps.mountMode ?? ctx.mountMode(),
  )
  const shouldMount = createMemo<boolean>(() => {
    const mode = effectiveMountMode()
    if (mode === 'keep-mounted') return true
    if (mode === 'lazy') return hasVisited()
    return isSelected()
  })

  return (
    <Show when={shouldMount()}>
      <div
        role="tabpanel"
        id={rawProps.id ?? ctx.panelIdFor(rawProps.value)}
        aria-labelledby={ctx.tabIdFor(rawProps.value)}
        class={rawProps.class ? `creo-tabs-panel ${rawProps.class}` : 'creo-tabs-panel'}
        tabindex={rawProps.tabindex ?? (isSelected() ? 0 : -1)}
        hidden={!isSelected() ? true : undefined}
        {...rest}
      >
        {rawProps.children}
      </div>
    </Show>
  )
}
