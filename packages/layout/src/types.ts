/** Consumer-supplied pane identity; `kind` is opaque to the layout protocol. */
export interface PaneRef {
  readonly id: string
  readonly kind?: string
  readonly label?: string
}

/** Vertical stack of pane IDs within a column (topology only, no sizes). */
export interface Column {
  readonly panes: readonly string[]
}

/** Horizontal sequence of columns. */
export interface Structure {
  readonly columns: readonly Column[]
}

/** Raw attention weights (`paneId -> weight >= 0`; `0` hides the pane while retaining membership). */
export type Attention = Readonly<Record<string, number>>

export interface Layout {
  readonly structure: Structure
  readonly attention: Attention
  /** Column width locks (`paneId -> width share in (0, 1)`); dormant while floating or hidden. */
  readonly locks?: Readonly<Record<string, number>>
}

/** Named immutable layout snapshot. */
export interface Scene {
  readonly id: string
  readonly name: string
  readonly layout: Layout
  readonly description?: string
}

/** Normalized continuous rectangle in `[0, 1]` coordinates. */
export interface Rect {
  readonly x: number
  readonly y: number
  readonly w: number
  readonly h: number
}

export interface ResolvedPane {
  readonly rect: Rect
  /** Normalized attention share across all visible panes. */
  readonly attention: number
  readonly floating: boolean
}

export type ResolvedMap = Readonly<Record<string, ResolvedPane>>

/** Shared immutable empty layout; frozen to prevent accidental mutation across scopes. */
export const EMPTY_LAYOUT: Layout = Object.freeze({
  structure: Object.freeze({ columns: Object.freeze([]) }),
  attention: Object.freeze({}),
})
