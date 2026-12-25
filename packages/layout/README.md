# @chronista-club/creo-ui-layout

> **Agent クイック入口**: 全体地図・他パッケージとの選び方は [`docs/guide/00-agent-entry.md`](../../docs/guide/00-agent-entry.md) を参照してください。

Layout Engine — attention 連続場 + 構造 + scrub の protocol core。

- **設計 SSOT**: [docs/design/layout-engine.md](../../docs/design/layout-engine.md)（LE-1〜LE-20）
- **LE-P0 (`@chronista-club/creo-ui-layout`)**: protocol types + 純 calculation（`resolve` / `interpolate` / gestures / 記法）+ property test。
  core は **DOM / SolidJS 依存ゼロ**（`solid-js` / `@solidjs/web` は `peerDependenciesMeta` で `optional: true` のため、非 Solid 環境や Node / Worker からも単独導入・型検査・実行が可能）。
- **LE-P1 (`@chronista-club/creo-ui-layout/solid`)**: SolidJS 2.0 reference 実装（`PaneStage` + `useEngineResolved`、action 層。利用時のみ `solid-js` / `@solidjs/web` `^2.0.0` が必要）。
  `pane.id` 単位で host div を維持し reparent しない（LE-10、`panes` 配列再生成でも DOM を保持）。非表示時は `inert` とフォーカス退避を自動適用し、float ドラッグは入力要素・`[data-pane-no-drag]` を保護（または `[data-pane-drag-handle]` 限定）し `pointercancel` で確実に解除する。motion なし（時間は driver = LE-P3）。
  dogfood: site の `/lab/layout`（secondary）。
- 場（attention ∈ [0,1]）が唯一のサイズ真実源。0 = 非表示。構造は軸交代 + 所属のみ
  （記法 `ec | cv/pp ~ board`、サイズを持たない）。

```bash
bun test packages/layout/src   # property + golden（記法文字列で書かれた読める仕様）
```

primary consumer / dogfood は Vantage Point（VP `docs/design/49-gui-layout-engine.md`）。
