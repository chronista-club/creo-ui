import { Dynamic, type JSX } from '@solidjs/web'
import { type Component, createMemo, For, Show } from 'solid-js'
import styles from './CURail.module.css'
import { type RailDef, railById, railsByOrder, selectRailId } from './railRegistry'
import type { EdgeRegion } from './regions'

/** Rail を配置できる横軸 edge (`leftEdge` | `rightEdge`) */
export type RailRegion = Extract<EdgeRegion, 'leftEdge' | 'rightEdge'>

interface CURailProps {
  registry: readonly RailDef[]
  pathname: string
  onNavigate: (route: string) => void
  resolveLabel?: (labelKey: string) => string
  region?: RailRegion
  peekWidth?: number | string
  resizing?: boolean
  peekOpen?: boolean
  keepPeeksMounted?: boolean
  columnCenter?: JSX.Element
  columnBottom?: JSX.Element
  peekFooter?: JSX.Element
}

/**
 * Router-agnostic な Rail System (`column` 48px + `peek` default 240px)。
 * 選択中 Rail は `pathname` から `selectRailId` (最長 prefix 一致) で導出する。
 * `region="rightEdge"` では column と peek の並び・境界線を反転して center 側に開く。
 */
export const CURail: Component<CURailProps> = (props) => {
  const rails = createMemo(() => railsByOrder(props.registry))
  const topRails = createMemo(() => rails().filter((r) => (r.anchor ?? 'top') === 'top'))
  const bottomRails = createMemo(() => rails().filter((r) => r.anchor === 'bottom'))
  const selectedId = createMemo(() => selectRailId(props.pathname, props.registry))
  const selected = createMemo(() => railById(props.registry, selectedId()))
  const peekOpen = () => props.peekOpen ?? true
  const expanded = createMemo(() => peekOpen() && selected() !== undefined)

  const label = (rail: RailDef) =>
    props.resolveLabel ? props.resolveLabel(rail.labelKey) : rail.labelKey
  const peekWidth = () => {
    const w = props.peekWidth
    if (w === undefined) return undefined
    return typeof w === 'number' ? `${w}px` : w
  }

  const RailButton = (p: { rail: RailDef }) => (
    <button
      type="button"
      class={styles.icon}
      data-rail={p.rail.id}
      aria-label={label(p.rail)}
      title={label(p.rail)}
      aria-current={p.rail.id === selectedId() ? 'page' : undefined}
      onClick={() => props.onNavigate(p.rail.route)}
    >
      <Dynamic component={p.rail.icon} />
    </button>
  )

  return (
    <div
      class={styles.rail}
      data-region={props.region ?? 'leftEdge'}
      style={peekWidth() === undefined ? undefined : { '--cu-rail-peek-width': peekWidth() }}
    >
      <nav class={styles.column} aria-label="Rail">
        <div class={`${styles.anchorTop} anchor-top`}>
          <For each={topRails()}>{(rail) => <RailButton rail={rail} />}</For>
        </div>
        <Show
          when={
            props.columnCenter !== undefined ||
            bottomRails().length > 0 ||
            props.columnBottom !== undefined
          }
        >
          <div class={`${styles.anchorCenter} anchor-center`}>{props.columnCenter}</div>
        </Show>
        <Show when={bottomRails().length > 0 || props.columnBottom !== undefined}>
          <div class={`${styles.anchorBottom} anchor-bottom`}>
            {props.columnBottom}
            <For each={bottomRails()}>{(rail) => <RailButton rail={rail} />}</For>
          </div>
        </Show>
      </nav>
      <div
        class={styles.peek}
        data-expanded={expanded() ? 'true' : 'false'}
        data-resizing={props.resizing ? 'true' : undefined}
      >
        <Show when={peekOpen()}>
          <Show
            when={props.keepPeeksMounted}
            fallback={
              <Show when={selected()}>{(rail) => <Dynamic component={rail().peek} />}</Show>
            }
          >
            <For each={rails()}>
              {(rail) => (
                <section
                  class={styles.peekBody}
                  data-peek={rail.id}
                  hidden={rail.id !== selectedId()}
                >
                  <Dynamic component={rail.peek} />
                </section>
              )}
            </For>
          </Show>
          {props.peekFooter}
        </Show>
      </div>
    </div>
  )
}
