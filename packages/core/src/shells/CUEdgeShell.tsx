import type { JSX } from '@solidjs/web'
import { type Component, Show } from 'solid-js'
import styles from './CUEdgeShell.module.css'

export type EdgeSpan = 'center' | 'full'

interface CUEdgeShellProps {
  children: JSX.Element
  leftEdge?: JSX.Element
  rightEdge?: JSX.Element
  upEdge?: JSX.Element
  downEdge?: JSX.Element
  /** `upEdge` を左右 edge の上まで全幅で伸ばすか (default: `'center'`、`'full'` で SwiftUI 版と同じ全幅配置) */
  upEdgeSpan?: EdgeSpan
  /** `downEdge` を左右 edge の下まで全幅で伸ばすか (default: `'center'`) */
  downEdgeSpan?: EdgeSpan
  class?: string
}

/**
 * 4 edge (`leftEdge` / `rightEdge` / `upEdge` / `downEdge`) が `center` (`children`) を囲む 3x3 Edge Ring。
 * 未指定の edge は DOM を描画せず auto track が 0 に畳まれる。各領域には `data-region` を付与。
 */
export const CUEdgeShell: Component<CUEdgeShellProps> = (props) => (
  <div
    class={`${styles.edgeShell}${props.class ? ` ${props.class}` : ''}`}
    data-up-span={props.upEdgeSpan ?? 'center'}
    data-down-span={props.downEdgeSpan ?? 'center'}
  >
    <Show when={props.upEdge}>
      <div class={styles.upEdge} data-region="upEdge">
        {props.upEdge}
      </div>
    </Show>
    <Show when={props.leftEdge}>
      <div class={styles.leftEdge} data-region="leftEdge">
        {props.leftEdge}
      </div>
    </Show>
    <div class={styles.center} data-region="center">
      {props.children}
    </div>
    <Show when={props.rightEdge}>
      <div class={styles.rightEdge} data-region="rightEdge">
        {props.rightEdge}
      </div>
    </Show>
    <Show when={props.downEdge}>
      <div class={styles.downEdge} data-region="downEdge">
        {props.downEdge}
      </div>
    </Show>
  </div>
)
