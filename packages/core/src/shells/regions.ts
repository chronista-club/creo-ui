/** center を囲む 4 edge */
export type EdgeRegion = 'leftEdge' | 'rightEdge' | 'upEdge' | 'downEdge'

/** 隣接 2 edge の積 = corner */
export type CornerRegion = 'cornerTL' | 'cornerTR' | 'cornerBL' | 'cornerBR'

/** Principal Layout の全 region */
export type Region = EdgeRegion | CornerRegion | 'center'
