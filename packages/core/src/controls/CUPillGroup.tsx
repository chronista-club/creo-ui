import type { JSX } from '@solidjs/web'
import {
  type Accessor,
  createContext,
  createEffect,
  createMemo,
  createSignal,
  For,
  omit,
  onCleanup,
  onSettled,
  Show,
  untrack,
  useContext,
} from 'solid-js'
import {
  type CUPillGroupLabelDisplay,
  type CUPillGroupOptions,
  cuPillGroupAttrs,
  easeOutPillGlide,
  PILL_GROUP_GLIDE_MS,
  PILL_GROUP_SETTLE_MS,
  pillInkFlipDelayMs,
} from './pill-group-attrs'

export type {
  CUPillGroupAttrs,
  CUPillGroupLabelDisplay,
  CUPillGroupOptions,
  CUPillGroupSize,
  CUPillGroupTone,
} from './pill-group-attrs'

export interface CUPillItemSpec {
  /** 項目を一意に識別する値 */
  readonly value: string
  /** 表示ラベル */
  readonly label: JSX.Element
  /** アイコンのみ折りたたみ時のツールチップ／`aria-label` 用プレーン文字列（`label` が文字列の場合は自動補完） */
  readonly ariaLabel?: string
  /** 先頭アイコン（`labelDisplay="active"` で非選択時にアイコン単体表示したい項目に指定） */
  readonly icon?: JSX.Element
  /** 末尾バッジ／未読数ピル */
  readonly badge?: JSX.Element
  /** 非活性フラグ（クリックおよび矢印キー移動をスキップ） */
  readonly disabled?: boolean
}

export interface CUPillRailSpec {
  /** レール識別子 */
  readonly id: string
  /** レール `<fieldset>` に付与する `aria-label` */
  readonly ariaLabel?: string
  /** セカンダリレール用の控えめな背景トーン */
  readonly subtle?: boolean
  /** このレールに属するピル項目一覧 */
  readonly items: readonly CUPillItemSpec[]
}

interface PillRect {
  x: number
  y: number
  w: number
  h: number
}

interface RegisteredPillButton {
  readonly token: symbol
  readonly value: () => string
  readonly disabled: () => boolean
  readonly getEl: () => HTMLButtonElement | undefined
}

interface CUPillGroupContextValue {
  readonly activeValue: Accessor<string | null>
  readonly inkValue: Accessor<string | null>
  readonly rovingTargetValue: Accessor<string | null>
  readonly labelDisplay: Accessor<CUPillGroupLabelDisplay>
  readonly cursorTargetValue: Accessor<string | null>
  readonly cursorPulse: Accessor<'a' | 'b'>
  readonly registerButton: (entry: RegisteredPillButton) => () => void
  readonly getOrderedEnabledButtons: () => RegisteredPillButton[]
  readonly handleItemActivate: (value: string, fromClick: boolean) => void
  readonly notifyFocusChange: (value: string, focused: boolean) => void
  readonly armKeyboardCursor: (value: string) => void
  readonly focusAndArmCursor: (entry: RegisteredPillButton) => void
  readonly shouldArmOnFocus: () => boolean
  readonly clearKeyboardCursor: (value?: string) => void
}

const CUPillGroupContext = createContext<CUPillGroupContextValue | null>(null)

function useCUPillGroupContext(componentName: string): CUPillGroupContextValue {
  const ctx = useContext(CUPillGroupContext)
  if (!ctx) {
    throw new Error(`[creo-ui] <${componentName}> must be used inside <CUPillGroup>`)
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

function sameStringArray(a: readonly string[], b: readonly string[]): boolean {
  if (a.length !== b.length) return false
  for (let i = 0; i < a.length; i++) {
    if (a[i] !== b[i]) return false
  }
  return true
}

function measurePillRelative(cluster: HTMLElement, btn: HTMLElement): PillRect | null {
  const cr = cluster.getBoundingClientRect()
  const br = btn.getBoundingClientRect()
  if (br.width <= 0 || br.height <= 0) return null
  return {
    x: br.left - cr.left + cluster.scrollLeft,
    y: br.top - cr.top + cluster.scrollTop,
    w: br.width,
    h: br.height,
  }
}

function prefersReducedMotionNow(): boolean {
  if (typeof window === 'undefined' || typeof window.matchMedia !== 'function') {
    return false
  }
  return window.matchMedia('(prefers-reduced-motion: reduce)').matches
}

function observeReducedMotion(onChange: (reduced: boolean) => void): () => void {
  if (typeof window === 'undefined' || typeof window.matchMedia !== 'function') {
    return () => {}
  }
  const mql = window.matchMedia('(prefers-reduced-motion: reduce)')
  const listener = (ev: MediaQueryListEvent) => onChange(ev.matches)
  if (typeof mql.addEventListener === 'function') {
    mql.addEventListener('change', listener)
    return () => mql.removeEventListener('change', listener)
  }
  return () => {}
}

export interface CUPillGroupProps
  extends CUPillGroupOptions,
    Omit<JSX.HTMLAttributes<HTMLElement>, 'onChange' | 'class'> {
  /** Controlled 時の選択値（未選択は `null`） */
  value?: string | null
  /** Uncontrolled 時の初期選択値（省略時は最初の有効項目、`null` 指定で初期未選択） */
  defaultValue?: string | null
  /** 選択値変更時のコールバック */
  onValueChange?: (value: string | null) => void
  /** 選択中の項目を再クリックしたときに `null`（未選択）へ解除するか (default: `false`) */
  allowDeselect?: boolean
  /** 単一レール構成の簡略指定（内部で 1 つの `<CUPillRail>` に包む） */
  items?: readonly CUPillItemSpec[]
  /** 複数レール構成の宣言的指定（レール間を単一の浮遊ピルが横断滑走する） */
  groups?: readonly CUPillRailSpec[]
  /** `items` 単一レール指定時に内部レールへ付与する `aria-label` */
  railAriaLabel?: string
  /** Compound 構成（`<CUPillRail>` / `<CUPillItem>`）の子要素 */
  children?: JSX.Element
}

/**
 * 複数レール横断で背景ピルが滑走（Synchro Glide）し、選択ラベル展開と
 * Rhythm 3 拍（`--rhythm-tempo-bpm` 基準・`creo-ui-rhythm` パッケージ依存ゼロ）で
 * 自然減衰する一時フォーカスカーソル枠を備えた標準ピルボタングループ。
 */
export function CUPillGroup(rawProps: CUPillGroupProps): JSX.Element {
  const rest = omit(
    rawProps,
    'tone',
    'size',
    'labelDisplay',
    'class',
    'value',
    'defaultValue',
    'onValueChange',
    'allowDeselect',
    'items',
    'groups',
    'railAriaLabel',
    'children',
  )

  let clusterRef: HTMLElement | undefined
  let indicatorRef: HTMLSpanElement | undefined
  let ro: ResizeObserver | undefined

  const [registeredButtons, setRegisteredButtons] = createSignal<readonly RegisteredPillButton[]>(
    [],
  )
  const [domOrderTick, setDomOrderTick] = createSignal(0)
  const [uncontrolledValue, setUncontrolledValue] = createSignal<string | null | undefined>(
    undefined,
  )
  const [focusedValue, setFocusedValue] = createSignal<string | null>(null)
  const [cursorTargetValue, setCursorTargetValue] = createSignal<string | null>(null)
  const [cursorPulse, setCursorPulse] = createSignal<'a' | 'b'>('a')

  const isControlled = () => rawProps.value !== undefined

  const firstDeclarativeEnabledValue = (): string | null => {
    if (rawProps.groups && rawProps.groups.length > 0) {
      for (const g of rawProps.groups) {
        const hit = g.items.find((it) => !it.disabled)
        if (hit) return hit.value
      }
      return null
    }
    if (rawProps.items && rawProps.items.length > 0) {
      return rawProps.items.find((it) => !it.disabled)?.value ?? null
    }
    return null
  }

  const getOrderedEnabledButtons = (): RegisteredPillButton[] => {
    domOrderTick()
    const enabled = registeredButtons().filter((entry) => {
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

  const activeValue = createMemo<string | null>(() => {
    if (isControlled()) return rawProps.value ?? null
    const current = uncontrolledValue()
    if (current !== undefined) return current
    if (rawProps.defaultValue !== undefined) return rawProps.defaultValue
    const declarativeFirst = firstDeclarativeEnabledValue()
    if (declarativeFirst !== null) return declarativeFirst
    const first = getOrderedEnabledButtons()[0]
    return first ? first.value() : null
  })

  // Hide indicator cleanly if `activeValue` is null OR points to an item not currently mounted
  const isIndicatorVisible = createMemo<boolean>(() => {
    const act = activeValue()
    if (act === null) return false
    return registeredButtons().some((entry) => entry.value() === act)
  })

  const rovingTargetValue = createMemo<string | null>(() => {
    const ordered = getOrderedEnabledButtons()
    if (ordered.length === 0) return null
    const foc = focusedValue()
    if (foc !== null && ordered.some((b) => b.value() === foc)) return foc
    const act = activeValue()
    if (act !== null && ordered.some((b) => b.value() === act)) return act
    return ordered[0]?.value() ?? null
  })

  const [inkValue, setInkValue] = createSignal<string | null>(untrack(activeValue))

  let indState: PillRect & { initialized: boolean } = {
    x: 0,
    y: 0,
    w: 0,
    h: 0,
    initialized: false,
  }
  let glideRafId: number | undefined
  let inkTimerId: ReturnType<typeof setTimeout> | undefined

  const clearGlideTimers = () => {
    if (glideRafId !== undefined) {
      cancelAnimationFrame(glideRafId)
      glideRafId = undefined
    }
    if (inkTimerId !== undefined) {
      clearTimeout(inkTimerId)
      inkTimerId = undefined
    }
  }

  const findButtonEl = (val: string | null): HTMLButtonElement | undefined => {
    if (val === null) return undefined
    const found = untrack(registeredButtons).find((entry) => entry.value() === val)
    return found?.getEl()
  }

  const writeIndicatorStyle = (rect: PillRect) => {
    if (!indicatorRef || !clusterRef) return
    clusterRef.dataset.pillReady = 'true'
    indicatorRef.style.width = `${rect.w.toFixed(2)}px`
    indicatorRef.style.height = `${rect.h.toFixed(2)}px`
    indicatorRef.style.transform = `translate3d(${rect.x.toFixed(2)}px, ${rect.y.toFixed(2)}px, 0)`
  }

  const snapIndicatorToActive = () => {
    const key = untrack(activeValue)
    if (key === null) return
    const btn = findButtonEl(key)
    if (!btn) {
      indState.initialized = false
      return
    }
    if (glideRafId === undefined && inkTimerId === undefined) {
      setInkValue(key)
    }
    if (!clusterRef || !indicatorRef) return
    const rect = measurePillRelative(clusterRef, btn)
    if (!rect) return
    indState = { ...rect, initialized: true }
    writeIndicatorStyle(rect)
  }

  onSettled(() => {
    setInkValue(untrack(activeValue))
    snapIndicatorToActive()

    const stopReducedMotion = observeReducedMotion((reduced) => {
      if (reduced) {
        clearGlideTimers()
        setInkValue(untrack(activeValue))
        snapIndicatorToActive()
      }
    })

    if (typeof ResizeObserver !== 'undefined' && clusterRef) {
      ro = new ResizeObserver(() => {
        if (glideRafId === undefined) {
          snapIndicatorToActive()
        }
      })
      ro.observe(clusterRef)
      for (const entry of untrack(registeredButtons)) {
        const el = entry.getEl()
        if (el) ro.observe(el)
      }
    }

    let mo: MutationObserver | undefined
    if (typeof MutationObserver !== 'undefined' && clusterRef) {
      mo = new MutationObserver(() => {
        setDomOrderTick((n) => n + 1)
        if (glideRafId === undefined) {
          snapIndicatorToActive()
        }
      })
      mo.observe(clusterRef, { childList: true, subtree: true })
    }

    return () => {
      stopReducedMotion()
      mo?.disconnect()
      ro?.disconnect()
      ro = undefined
    }
  })

  // Re-snap when item roster or DOM order changes dynamically while idle (including equal-width reorders)
  const orderedRegisteredValues = createMemo<readonly string[]>(
    () => getOrderedEnabledButtons().map((entry) => entry.value()),
    { equals: sameStringArray },
  )
  createEffect(
    () => [registeredButtons().length, orderedRegisteredValues()] as const,
    () => {
      if (glideRafId === undefined) {
        snapIndicatorToActive()
      }
    },
    { defer: true },
  )

  let lastAppliedValue: string | null = untrack(activeValue)

  createEffect(
    () => activeValue(),
    (nextKey) => {
      const prevKey = lastAppliedValue
      lastAppliedValue = nextKey
      clearGlideTimers()

      if (nextKey === null) {
        indState.initialized = false
        setInkValue(null)
        return
      }

      const hadVisiblePrev =
        prevKey !== null && (indState.initialized || findButtonEl(prevKey) !== undefined)
      const immediate = prefersReducedMotionNow() || !hadVisiblePrev
      if (immediate) {
        setInkValue(nextKey)
        glideRafId = requestAnimationFrame(() => {
          glideRafId = undefined
          snapIndicatorToActive()
        })
        return
      }

      setInkValue(null)
      inkTimerId = setTimeout(() => {
        inkTimerId = undefined
        setInkValue(nextKey)
      }, pillInkFlipDelayMs(PILL_GROUP_GLIDE_MS))

      if (!clusterRef || !indicatorRef) return
      const targetBtn = findButtonEl(nextKey)
      if (!targetBtn) {
        clearGlideTimers()
        indState.initialized = false
        return
      }

      const initialTarget = measurePillRelative(clusterRef, targetBtn)
      if (!indState.initialized) {
        const prevBtn = findButtonEl(prevKey)
        const prevRect = prevBtn ? measurePillRelative(clusterRef, prevBtn) : initialTarget
        if (prevRect) {
          indState = { ...prevRect, initialized: true }
        }
      }
      if (!indState.initialized) return

      const fromX = indState.x
      const fromY = indState.y
      const fromW = indState.w
      const fromH = indState.h
      const startTime = performance.now()

      const step = (now: number) => {
        if (!clusterRef || !indicatorRef) {
          clearGlideTimers()
          return
        }
        const liveBtn = findButtonEl(nextKey)
        const liveRect = liveBtn ? measurePillRelative(clusterRef, liveBtn) : null
        if (!liveRect) {
          clearGlideTimers()
          indState.initialized = false
          return
        }
        if (prefersReducedMotionNow()) {
          clearGlideTimers()
          indState = { ...liveRect, initialized: true }
          writeIndicatorStyle(liveRect)
          setInkValue(nextKey)
          return
        }

        const elapsed = Math.max(0, now - startTime)
        const glideT = Math.min(1, elapsed / PILL_GROUP_GLIDE_MS)
        const e = easeOutPillGlide(glideT)
        indState.x = fromX + (liveRect.x - fromX) * e
        indState.y = fromY + (liveRect.y - fromY) * e
        indState.w = fromW + (liveRect.w - fromW) * e
        indState.h = fromH + (liveRect.h - fromH) * e
        writeIndicatorStyle(indState)

        if (elapsed < PILL_GROUP_SETTLE_MS) {
          glideRafId = requestAnimationFrame(step)
        } else {
          glideRafId = undefined
          indState = { ...liveRect, initialized: true }
          writeIndicatorStyle(liveRect)
        }
      }

      glideRafId = requestAnimationFrame(step)
    },
    { defer: true },
  )

  onCleanup(() => {
    clearGlideTimers()
  })

  const handleItemActivate = (val: string, fromClick: boolean) => {
    const cur = untrack(activeValue)
    let next: string | null = val
    if (fromClick && rawProps.allowDeselect && cur === val) {
      next = null
    } else if (cur === val) {
      return
    }
    if (!isControlled()) {
      setUncontrolledValue(() => next)
    }
    rawProps.onValueChange?.(next)
  }

  let suppressNextFocusArm = false

  const armKeyboardCursor = (val: string) => {
    setCursorPulse((prev) => (prev === 'a' ? 'b' : 'a'))
    setCursorTargetValue(val)
  }

  const focusAndArmCursor = (entry: RegisteredPillButton) => {
    const val = entry.value()
    const el = entry.getEl()
    suppressNextFocusArm = true
    try {
      el?.focus()
    } finally {
      suppressNextFocusArm = false
    }
    armKeyboardCursor(val)
  }

  const shouldArmOnFocus = () => !suppressNextFocusArm

  const notifyFocusChange = (val: string, focused: boolean) => {
    if (focused) {
      setFocusedValue(() => val)
    } else if (untrack(focusedValue) === val) {
      setFocusedValue(null)
    }
  }

  const clearKeyboardCursor = (val?: string) => {
    if (val === undefined || untrack(cursorTargetValue) === val) {
      setCursorTargetValue(null)
    }
  }

  const registerButton = (entry: RegisteredPillButton) => {
    setRegisteredButtons((prev) => [...prev, entry])
    const el = entry.getEl()
    if (el) ro?.observe(el)
    if (
      glideRafId === undefined &&
      (!indState.initialized || entry.value() === untrack(activeValue))
    ) {
      snapIndicatorToActive()
    }
    return () => {
      const targetEl = entry.getEl()
      if (targetEl) ro?.unobserve(targetEl)
      const val = entry.value()
      notifyFocusChange(val, false)
      clearKeyboardCursor(val)
      setRegisteredButtons((prev) => prev.filter((item) => item.token !== entry.token))
    }
  }

  // Stabilize `<For>` keys by string ID so inline array recreation preserves button DOM & focus
  const groupIds = createMemo<readonly string[]>(() => (rawProps.groups ?? []).map((g) => g.id), {
    equals: sameStringArray,
  })
  const groupById = (id: string): CUPillRailSpec | undefined =>
    rawProps.groups?.find((g) => g.id === id)

  const singleItemValues = createMemo<readonly string[]>(
    () => (rawProps.items ?? []).map((it) => it.value),
    { equals: sameStringArray },
  )
  const singleItemByValue = (val: string): CUPillItemSpec | undefined =>
    rawProps.items?.find((it) => it.value === val)

  const labelDisplay = createMemo<CUPillGroupLabelDisplay>(() => rawProps.labelDisplay ?? 'active')
  const attrs = () =>
    cuPillGroupAttrs({
      tone: rawProps.tone,
      size: rawProps.size,
      labelDisplay: rawProps.labelDisplay,
      class: rawProps.class,
    })

  const ctx: CUPillGroupContextValue = {
    activeValue,
    inkValue,
    rovingTargetValue,
    labelDisplay,
    cursorTargetValue,
    cursorPulse,
    registerButton,
    getOrderedEnabledButtons,
    handleItemActivate,
    notifyFocusChange,
    armKeyboardCursor,
    focusAndArmCursor,
    shouldArmOnFocus,
    clearKeyboardCursor,
  }

  return (
    <CUPillGroupContext value={ctx}>
      <nav
        {...rest}
        {...attrs()}
        data-pill-managed="true"
        ref={(el) => {
          clusterRef = el
        }}
      >
        <span
          ref={(el) => {
            indicatorRef = el
          }}
          class="creo-pill-group-indicator"
          data-visible={isIndicatorVisible() ? 'true' : 'false'}
          aria-hidden="true"
        />

        <Show when={groupIds().length > 0}>
          <For each={groupIds()}>
            {(gid) => {
              const railItemValues = createMemo<readonly string[]>(
                () => (groupById(gid)?.items ?? []).map((it) => it.value),
                { equals: sameStringArray },
              )
              return (
                <CUPillRail aria-label={groupById(gid)?.ariaLabel} subtle={groupById(gid)?.subtle}>
                  <For each={railItemValues()}>
                    {(val) => {
                      const item = () => groupById(gid)?.items.find((it) => it.value === val)
                      return (
                        <CUPillItem
                          value={val}
                          icon={item()?.icon}
                          badge={item()?.badge}
                          ariaLabel={item()?.ariaLabel}
                          disabled={item()?.disabled}
                        >
                          {item()?.label}
                        </CUPillItem>
                      )
                    }}
                  </For>
                </CUPillRail>
              )
            }}
          </For>
        </Show>

        <Show when={groupIds().length === 0 && singleItemValues().length > 0}>
          <CUPillRail aria-label={rawProps.railAriaLabel}>
            <For each={singleItemValues()}>
              {(val) => {
                const item = () => singleItemByValue(val)
                return (
                  <CUPillItem
                    value={val}
                    icon={item()?.icon}
                    badge={item()?.badge}
                    ariaLabel={item()?.ariaLabel}
                    disabled={item()?.disabled}
                  >
                    {item()?.label}
                  </CUPillItem>
                )
              }}
            </For>
          </CUPillRail>
        </Show>

        {rawProps.children}
      </nav>
    </CUPillGroupContext>
  )
}

export interface CUPillRailProps
  extends Omit<JSX.FieldsetHTMLAttributes<HTMLFieldSetElement>, 'class'> {
  /** セカンダリレール用の控えめ背景トーン */
  subtle?: boolean
  class?: string
  children?: JSX.Element
}

/** `<CUPillGroup>` 内の 1 カプセルレール（セマンティック `<fieldset>` グループ） */
export function CUPillRail(rawProps: CUPillRailProps): JSX.Element {
  useCUPillGroupContext('CUPillRail')
  const rest = omit(rawProps, 'subtle', 'class', 'children')

  return (
    <fieldset
      {...rest}
      class={rawProps.class ? `creo-pill-group-rail ${rawProps.class}` : 'creo-pill-group-rail'}
      data-subtle={rawProps.subtle ? 'true' : undefined}
    >
      {rawProps.children}
    </fieldset>
  )
}

export interface CUPillItemProps
  extends Omit<JSX.ButtonHTMLAttributes<HTMLButtonElement>, 'value' | 'type' | 'class'> {
  /** この項目を一意に識別する値 */
  value: string
  /** 先頭アイコン */
  icon?: JSX.Element
  /** 末尾バッジ */
  badge?: JSX.Element
  /** アイコン折りたたみ時のツールチップ／`aria-label`（`children` が文字列の場合は自動推論） */
  ariaLabel?: string
  class?: string
  children?: JSX.Element
}

/** `<CUPillRail>` 内の個別ピルボタン */
export function CUPillItem(rawProps: CUPillItemProps): JSX.Element {
  const ctx = useCUPillGroupContext('CUPillItem')
  const rest = omit(
    rawProps,
    'value',
    'icon',
    'badge',
    'ariaLabel',
    'class',
    'disabled',
    'onClick',
    'onKeyDown',
    'onPointerDown',
    'onPointerUp',
    'onPointerCancel',
    'onFocus',
    'onBlur',
    'onAnimationEnd',
    'children',
  )

  let buttonEl: HTMLButtonElement | undefined
  let pointerDownActive = false
  const token = Symbol('CUPillItem')

  onSettled(() => {
    return ctx.registerButton({
      token,
      value: () => rawProps.value,
      disabled: () => Boolean(rawProps.disabled),
      getEl: () => buttonEl,
    })
  })

  const isActive = () => ctx.activeValue() === rawProps.value
  const hasActiveInk = () => ctx.inkValue() === rawProps.value
  const hasIcon = () => rawProps.icon !== undefined && rawProps.icon !== null
  const isLabelExpanded = () => !hasIcon() || ctx.labelDisplay() === 'always' || isActive()
  const isIconOnly = () => hasIcon() && !isLabelExpanded()
  const isRovingTarget = () => !rawProps.disabled && ctx.rovingTargetValue() === rawProps.value
  const isKbdFocused = () => ctx.cursorTargetValue() === rawProps.value

  const resolvedAccessibleLabel = () => {
    if (rawProps.ariaLabel) return rawProps.ariaLabel
    if (typeof rawProps['aria-label'] === 'string') return rawProps['aria-label']
    if (typeof rawProps.children === 'string') return rawProps.children
    return undefined
  }

  const handlePointerDown = (ev: PointerEvent) => {
    pointerDownActive = true
    ctx.clearKeyboardCursor(rawProps.value)
    invokeHandler(rawProps.onPointerDown, ev)
  }

  const handlePointerEnd = (ev: PointerEvent, userHandler: unknown) => {
    pointerDownActive = false
    invokeHandler(userHandler, ev)
  }

  const handleFocus = (ev: FocusEvent) => {
    if (!rawProps.disabled) {
      ctx.notifyFocusChange(rawProps.value, true)
    }
    if (!pointerDownActive && !rawProps.disabled && ctx.shouldArmOnFocus()) {
      ctx.armKeyboardCursor(rawProps.value)
    }
    pointerDownActive = false
    invokeHandler(rawProps.onFocus, ev)
  }

  const handleBlur = (ev: FocusEvent) => {
    pointerDownActive = false
    ctx.notifyFocusChange(rawProps.value, false)
    ctx.clearKeyboardCursor(rawProps.value)
    invokeHandler(rawProps.onBlur, ev)
  }

  const handleAnimationEnd = (ev: AnimationEvent) => {
    if (
      ev.animationName === 'creo-pill-group-cursor-a' ||
      ev.animationName === 'creo-pill-group-cursor-b'
    ) {
      ctx.clearKeyboardCursor(rawProps.value)
    }
    invokeHandler(rawProps.onAnimationEnd, ev)
  }

  const handleClick = (ev: MouseEvent) => {
    pointerDownActive = false
    if (rawProps.disabled) {
      ev.preventDefault()
      return
    }
    ctx.handleItemActivate(rawProps.value, true)
    invokeHandler(rawProps.onClick, ev)
  }

  const handleKeyDown = (ev: KeyboardEvent) => {
    invokeHandler(rawProps.onKeyDown, ev)
    if (ev.defaultPrevented || rawProps.disabled) return

    const ordered = ctx.getOrderedEnabledButtons()
    if (ordered.length === 0) return
    const currentIndex = ordered.findIndex((entry) => entry.value() === rawProps.value)
    if (currentIndex === -1) return

    let nextEntry: RegisteredPillButton | undefined
    if (ev.key === 'ArrowRight' || ev.key === 'ArrowDown') {
      nextEntry = ordered[(currentIndex + 1) % ordered.length]
    } else if (ev.key === 'ArrowLeft' || ev.key === 'ArrowUp') {
      nextEntry = ordered[(currentIndex - 1 + ordered.length) % ordered.length]
    } else if (ev.key === 'Home') {
      nextEntry = ordered[0]
    } else if (ev.key === 'End') {
      nextEntry = ordered[ordered.length - 1]
    } else if (ev.key === ' ' || ev.key === 'Enter') {
      // Arm 3-beat cursor and let native <button> synthesize click so custom <CUPillItem onClick> also fires
      ctx.armKeyboardCursor(rawProps.value)
      return
    } else {
      return
    }

    if (!nextEntry) return
    ev.preventDefault()
    const nextVal = nextEntry.value()
    pointerDownActive = false
    ctx.focusAndArmCursor(nextEntry)
    ctx.handleItemActivate(nextVal, false)
  }

  return (
    <button
      {...rest}
      ref={(el) => {
        buttonEl = el
      }}
      type="button"
      class={rawProps.class ? `creo-pill-group-item ${rawProps.class}` : 'creo-pill-group-item'}
      disabled={rawProps.disabled}
      tabindex={rawProps.disabled ? -1 : isRovingTarget() ? 0 : -1}
      aria-label={resolvedAccessibleLabel()}
      aria-pressed={isActive() ? 'true' : 'false'}
      data-active={isActive() ? 'true' : 'false'}
      data-ink={hasActiveInk() ? 'active' : 'normal'}
      data-icon-only={isIconOnly() ? 'true' : 'false'}
      data-tooltip={isIconOnly() ? resolvedAccessibleLabel() : undefined}
      data-kbd-focus={isKbdFocused() ? 'true' : undefined}
      data-cursor-pulse={isKbdFocused() ? ctx.cursorPulse() : undefined}
      onPointerDown={handlePointerDown}
      onPointerUp={(ev) => handlePointerEnd(ev, rawProps.onPointerUp)}
      onPointerCancel={(ev) => handlePointerEnd(ev, rawProps.onPointerCancel)}
      onFocus={handleFocus}
      onBlur={handleBlur}
      onAnimationEnd={handleAnimationEnd}
      onClick={handleClick}
      onKeyDown={handleKeyDown}
    >
      <Show when={hasIcon()}>
        <span class="creo-pill-group-icon" aria-hidden="true">
          {rawProps.icon}
        </span>
      </Show>
      <Show when={rawProps.children !== undefined && rawProps.children !== null}>
        <span
          class="creo-pill-group-label"
          data-expanded={isLabelExpanded() ? 'true' : 'false'}
          data-no-icon={hasIcon() ? 'false' : 'true'}
          aria-hidden={resolvedAccessibleLabel() !== undefined ? 'true' : undefined}
        >
          <span class="creo-pill-group-label-inner">{rawProps.children}</span>
        </span>
      </Show>
      <Show when={rawProps.badge !== undefined && rawProps.badge !== null}>
        <span class="creo-pill-group-badge">{rawProps.badge}</span>
      </Show>
    </button>
  )
}
