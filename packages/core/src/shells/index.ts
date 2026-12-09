/**
 * creo-ui/shells — Layered Surface page grammar primitives
 *
 * Principal Layout (Edge Ring + Rail) — docs/design/principal-layout.md。
 * primitive component prefix は `CU*`。
 */

export { CUEdgeShell } from './CUEdgeShell'
export { CUFacetGrid } from './CUFacetGrid'
export { CUPageShell } from './CUPageShell'
export { CURail, type RailRegion } from './CURail'
export {
  type RailAnchor,
  type RailAspect,
  type RailDef,
  selectRailId,
} from './railRegistry'
export type { CornerRegion, EdgeRegion, Region } from './regions'
