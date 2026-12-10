import type { JSX } from '@solidjs/web'
import type { Component } from 'solid-js'
import styles from './CUPageShell.module.css'

interface CUPageShellProps {
  children: JSX.Element
  maxWidth?: string
  noAnimation?: boolean
  class?: string
}

/**
 * Full-canvas `<main>` page wrapper (`maxWidth` default `1100px` / `--creo-page-shell-max-width`)。
 * 既定で entrance animation を適用 (`noAnimation` または `prefers-reduced-motion` で無効化)。
 */
export const CUPageShell: Component<CUPageShellProps> = (props) => (
  <main
    class={`${styles.creoPageShell}${props.class ? ` ${props.class}` : ''}`}
    style={props.maxWidth ? { '--creo-page-shell-max-width': props.maxWidth } : undefined}
  >
    <div
      class={`${styles.creoPageShellInner}${props.noAnimation ? '' : ` ${styles.creoPageShellEntrance}`}`}
    >
      {props.children}
    </div>
  </main>
)
