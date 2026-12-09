/**
 * Principal Layout — 位置語彙 (PL-2)
 *
 * docs/design/principal-layout.md §2-3。
 * region は位置 (どこ) で命名する。「sidebar」のような位置を持たない語を禁ずる。
 */

/** center を囲む 4 edge */
export type EdgeRegion = 'leftEdge' | 'rightEdge' | 'upEdge' | 'downEdge'

/** 隣接 2 edge の積 = corner */
export type CornerRegion = 'cornerTL' | 'cornerTR' | 'cornerBL' | 'cornerBR'

/** Principal Layout の全 region */
export type Region = EdgeRegion | CornerRegion | 'center'
