import type { JSX } from '@solidjs/web'
import { createEffect, createMemo, createSignal, For, omit, onCleanup, Show } from 'solid-js'
import type { CUTabsActivationMode, CUTabsSize } from './tabs-attrs'

export interface CUPinnableTabItem<ID = string> {
  readonly id: ID
  readonly title: string
  /** タイトル横に添える補足（例: パート名 `"Kbd"` やディレクトリ名） */
  readonly subtitle?: string
  /** タイトル先頭のアイコン要素 */
  readonly icon?: JSX.Element
  /** `false` のタブは未ピンの追従プレビュー枠として破線・イタリックで描画 */
  readonly isPinned: boolean
  /** 個別に閉じるボタンを隠したい場合 `false` (default: `true`) */
  readonly closable?: boolean
}

export interface CUPinnableTabBarLabels {
  readonly pin?: (title: string) => string
  readonly unpin?: (title: string) => string
  readonly close?: (title: string) => string
  readonly pinHint?: string
  readonly unpinHint?: string
  readonly closeHint?: string
}

export interface CUPinnableTabBarProps<ID = string>
  extends Omit<JSX.HTMLAttributes<HTMLDivElement>, 'onSelect' | 'onClose'> {
  /** 表示するタブ一覧（`CUPinnableTabState.orderedIDs` 順） */
  items: readonly CUPinnableTabItem<ID>[]
  /** 現在アクティブなタブ ID */
  activeID: ID | null | undefined
  /** タブ選択時コールバック */
  onSelect: (id: ID) => void
  /** ピン留めトグル時コールバック */
  onTogglePin: (id: ID) => void
  /** ダブルクリックで未ピンプレビューをピン昇格する際の明示コールバック（省略時は `onTogglePin`） */
  onPin?: (id: ID) => void
  /** 閉じるボタン・中クリック時のコールバック（省略時は閉じる操作非表示） */
  onClose?: (id: ID) => void
  /** 左端スロット（スイッチャ・メニュー等） */
  leading?: JSX.Element
  /** 右端スロット（新規タブ `+` ボタン等） */
  trailing?: JSX.Element
  /** size tier (default: `'m'`) */
  size?: CUTabsSize
  /** 矢印キー移動時に即時選択するか Enter/Space 確定にするか (default: `'automatic'`) */
  activationMode?: CUTabsActivationMode
  /** 内部 `role="tablist"` に付与するアクセシブル名 */
  listAriaLabel?: string
  /** スクリーンリーダー・ツールチップ文言のカスタマイズ */
  labels?: CUPinnableTabBarLabels
}

function sameIDArray<ID>(a: readonly ID[], b: readonly ID[]): boolean {
  if (a.length !== b.length) return false
  for (let i = 0; i < a.length; i++) {
    if (!Object.is(a[i], b[i])) return false
  }
  return true
}

/**
 * ピン留めタブ × N ＋ 未ピン追従プレビュー × 1 のワークスペースタブバー。
 * Swift 版 `CUPinnableTabBar` と対になる Web 実装。
 *
 * - 区画（外帯）は直角、クリック可能な個体（タブチップ）は `radius-s`
 * - 選択・ピン・閉じるを兄弟の `<button>` に分離し、ボタンの入れ子を作らない
 * - `item.id` 基準で DOM を維持するため、`items` 配列が毎レンダー再生成されてもフォーカスを失わない
 * - 未ピンタブのダブルクリックでピン昇格、中クリックで閉じる操作に対応
 */
export function CUPinnableTabBar<ID = string>(rawProps: CUPinnableTabBarProps<ID>): JSX.Element {
  const rest = omit(
    rawProps,
    'items',
    'activeID',
    'onSelect',
    'onTogglePin',
    'onPin',
    'onClose',
    'leading',
    'trailing',
    'size',
    'activationMode',
    'listAriaLabel',
    'labels',
    'class',
    'children',
  )

  let stripEl: HTMLDivElement | undefined
  const chipEls = new Map<ID, HTMLDivElement>()
  const selectButtonEls = new Map<ID, HTMLButtonElement>()
  const [focusedID, setFocusedID] = createSignal<ID | undefined>(undefined)

  const itemsById = createMemo(() => {
    const map = new Map<ID, CUPinnableTabItem<ID>>()
    for (const item of rawProps.items) {
      if (!map.has(item.id)) {
        map.set(item.id, item)
      }
    }
    return map
  })

  const itemIDs = createMemo<readonly ID[]>(() => Array.from(itemsById().keys()), {
    equals: sameIDArray,
  })

  const rovingTargetID = createMemo<ID | undefined>(() => {
    const ids = itemIDs()
    const focused = focusedID()
    if (focused !== undefined && ids.includes(focused)) return focused
    const active = rawProps.activeID
    if (active != null && ids.includes(active)) return active
    return ids[0]
  })

  createEffect(
    () => rawProps.activeID,
    (active) => {
      if (active == null) return
      const chip = chipEls.get(active)
      if (chip && typeof chip.scrollIntoView === 'function') {
        chip.scrollIntoView({ block: 'nearest', inline: 'nearest' })
      }
    },
  )

  const handleStripKeyDown = (ev: KeyboardEvent): void => {
    if (ev.defaultPrevented) return
    const ids = itemIDs()
    if (ids.length === 0) return

    const currentIndex = ids.findIndex((id) => {
      const btn = selectButtonEls.get(id)
      return Boolean(btn && (btn === document.activeElement || btn === ev.target))
    })
    if (currentIndex === -1) return

    let targetIndex = -1
    if (ev.key === 'ArrowRight') {
      targetIndex = (currentIndex + 1) % ids.length
    } else if (ev.key === 'ArrowLeft') {
      targetIndex = (currentIndex - 1 + ids.length) % ids.length
    } else if (ev.key === 'Home') {
      targetIndex = 0
    } else if (ev.key === 'End') {
      targetIndex = ids.length - 1
    }

    if (targetIndex === -1) return
    ev.preventDefault()

    const nextID = ids[targetIndex]
    if (nextID === undefined) return
    setFocusedID(() => nextID)
    selectButtonEls.get(nextID)?.focus()
    if ((rawProps.activationMode ?? 'automatic') === 'automatic') {
      rawProps.onSelect(nextID)
    }
  }

  const handleStripFocusOut = (ev: FocusEvent): void => {
    const nextTarget = ev.relatedTarget
    if (!stripEl || !(nextTarget instanceof Node) || !stripEl.contains(nextTarget)) {
      setFocusedID(undefined)
    }
  }

  return (
    <div
      class={rawProps.class ? `creo-pinnable-tabs ${rawProps.class}` : 'creo-pinnable-tabs'}
      data-size={rawProps.size === 'm' ? undefined : rawProps.size}
      {...rest}
    >
      <Show when={rawProps.leading !== undefined}>
        <div class="creo-pinnable-tabs-leading">{rawProps.leading}</div>
      </Show>

      <div
        ref={(el) => {
          stripEl = el
        }}
        role="tablist"
        aria-orientation="horizontal"
        aria-label={rawProps.listAriaLabel}
        class="creo-pinnable-tabs-strip"
        onKeyDown={handleStripKeyDown}
        onFocusOut={handleStripFocusOut}
      >
        <For each={itemIDs()}>
          {(id) => {
            const item = () => itemsById().get(id)
            const isActive = createMemo(() => Object.is(rawProps.activeID, id))
            const isPinned = createMemo(() => item()?.isPinned ?? false)
            const canClose = createMemo(
              () => rawProps.onClose !== undefined && item()?.closable !== false,
            )

            onCleanup(() => {
              chipEls.delete(id)
              selectButtonEls.delete(id)
            })

            const selectAriaLabel = createMemo(() => {
              const current = item()
              if (!current) return String(id)
              return current.subtitle ? `${current.title} ${current.subtitle}` : current.title
            })

            const pinAriaLabel = createMemo(() => {
              const title = item()?.title ?? String(id)
              if (isPinned()) {
                return rawProps.labels?.unpin
                  ? rawProps.labels.unpin(title)
                  : `${title} のピン留めを外す`
              }
              return rawProps.labels?.pin ? rawProps.labels.pin(title) : `${title} をピン留め`
            })

            const pinHint = createMemo(() =>
              isPinned()
                ? (rawProps.labels?.unpinHint ?? 'ピン留めを外す')
                : (rawProps.labels?.pinHint ?? 'ピン留め'),
            )

            const closeAriaLabel = createMemo(() => {
              const title = item()?.title ?? String(id)
              return rawProps.labels?.close ? rawProps.labels.close(title) : `${title} を閉じる`
            })

            const closeHint = () => rawProps.labels?.closeHint ?? '閉じる'

            const handleChipMouseDown = (ev: MouseEvent): void => {
              if (ev.button === 1 && canClose()) {
                ev.preventDefault()
              }
            }

            const handleChipAuxClick = (ev: MouseEvent): void => {
              if (ev.button === 1 && canClose()) {
                ev.preventDefault()
                rawProps.onClose?.(id)
              }
            }

            const handleSelectClick = (): void => {
              setFocusedID(() => id)
              rawProps.onSelect(id)
            }

            const handleSelectDblClick = (): void => {
              if (!isPinned()) {
                if (rawProps.onPin) {
                  rawProps.onPin(id)
                } else {
                  rawProps.onTogglePin(id)
                }
              }
            }

            const handleSelectFocus = (): void => {
              setFocusedID(() => id)
            }

            return (
              <div
                ref={(el) => {
                  chipEls.set(id, el)
                }}
                role="presentation"
                class="creo-pinnable-tabs-chip"
                data-active={isActive() ? 'true' : undefined}
                data-pinned={isPinned() ? 'true' : 'false'}
              >
                <button
                  ref={(el) => {
                    selectButtonEls.set(id, el)
                  }}
                  type="button"
                  role="tab"
                  class="creo-pinnable-tabs-select"
                  aria-selected={isActive() ? 'true' : 'false'}
                  aria-label={selectAriaLabel()}
                  tabindex={Object.is(rovingTargetID(), id) ? 0 : -1}
                  onClick={handleSelectClick}
                  onDblClick={handleSelectDblClick}
                  onMouseDown={handleChipMouseDown}
                  onAuxClick={handleChipAuxClick}
                  onFocus={handleSelectFocus}
                >
                  <Show when={item()?.icon !== undefined}>
                    <span class="creo-pinnable-tabs-icon" aria-hidden="true">
                      {item()?.icon}
                    </span>
                  </Show>
                  <span class="creo-pinnable-tabs-title">{item()?.title}</span>
                  <Show when={item()?.subtitle}>
                    <span class="creo-pinnable-tabs-subtitle">{item()?.subtitle}</span>
                  </Show>
                </button>

                <button
                  type="button"
                  class="creo-pinnable-tabs-action"
                  data-action="pin"
                  aria-pressed={isPinned() ? 'true' : 'false'}
                  aria-label={pinAriaLabel()}
                  title={pinHint()}
                  onClick={() => rawProps.onTogglePin(id)}
                >
                  <svg width="12" height="12" viewBox="0 0 16 16" fill="none" aria-hidden="true">
                    <path
                      d="M9.8 2.2L13.8 6.2L12.4 7.6L11.3 6.5L8.5 9.3L9.2 12.1L7.8 13.5L5.3 11L2.2 14.1L1.9 13.8L5 10.7L2.5 8.2L3.9 6.8L6.7 7.5L9.5 4.7L8.4 3.6L9.8 2.2Z"
                      fill={isPinned() ? 'currentColor' : 'none'}
                      stroke="currentColor"
                      stroke-width="1.3"
                      stroke-linejoin="round"
                    />
                  </svg>
                </button>

                <Show when={canClose()}>
                  <button
                    type="button"
                    class="creo-pinnable-tabs-action"
                    data-action="close"
                    aria-label={closeAriaLabel()}
                    title={closeHint()}
                    onClick={() => rawProps.onClose?.(id)}
                  >
                    <svg width="12" height="12" viewBox="0 0 16 16" fill="none" aria-hidden="true">
                      <path
                        d="M4 4L12 12M12 4L4 12"
                        stroke="currentColor"
                        stroke-width="1.5"
                        stroke-linecap="round"
                      />
                    </svg>
                  </button>
                </Show>
              </div>
            )
          }}
        </For>
      </div>

      <Show when={rawProps.trailing !== undefined}>
        <div class="creo-pinnable-tabs-trailing">{rawProps.trailing}</div>
      </Show>
    </div>
  )
}
