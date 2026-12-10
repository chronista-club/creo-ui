import type { JSX } from '@solidjs/web'
import type { Component } from 'solid-js'
import styles from './CUFacetGrid.module.css'

interface CUFacetGridProps {
  children: JSX.Element
  sidebarWidth?: string
  maxWidth?: string
  class?: string
}

/**
 * 2-col page grid primitive (`minmax(0, 1fr)` main + `sidebarWidth` default `320px`, `maxWidth` default `1100px`)。
 * `920px` 以下で 1-col に collapse。`--creo-facet-grid-sidebar-width` / `--creo-facet-grid-max-width` で上書き可能。
 */
export const CUFacetGrid: Component<CUFacetGridProps> = (props) => (
  <div
    class={`${styles.creoFacetGrid}${props.class ? ` ${props.class}` : ''}`}
    style={{
      ...(props.maxWidth && { '--creo-facet-grid-max-width': props.maxWidth }),
      ...(props.sidebarWidth && {
        '--creo-facet-grid-sidebar-width': props.sidebarWidth,
      }),
    }}
  >
    {props.children}
  </div>
)
