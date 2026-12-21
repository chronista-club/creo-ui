# creo-ui

> Creo エコシステムのためのデザインシステムです。単一の W3C Design Tokens (DTCG) から、Web / Apple / Rust を横断するビジュアルアイデンティティと Editor Mode 基盤を配布します。

**Creo ID** がテナントのアイデンティティ（「誰の空間か」）を表すのに対して、**creo-ui** はビジュアルアイデンティティ（「どう見えるか」）を担います。

> **AI Agent / Consumer 向け入口**: まず [`docs/guide/00-agent-entry.md`](./docs/guide/00-agent-entry.md)（全 11 パッケージ横断の 1 枚地図・設計原則・Shell 選び方）と [`docs/guide/creo-inspector.md`](./docs/guide/creo-inspector.md)（最新 Editor Mode・KDL Deck・`CreoRack`・Review ピッカーガイド）を参照してください。

## 対応 Platform

Support Tier（約束の強さの段階）の定義と運用は [docs/design/support-tiers.md](./docs/design/support-tiers.md) を参照。

| Platform | Tier | Package | 配布先 | 出力 |
|---|---|---|---|---|
| Web (SolidJS 2.0 + CSS) | 1 | `@chronista-club/creo-ui` 他 5 公開 pkg | [npmjs.com](https://www.npmjs.com/package/@chronista-club/creo-ui) | CSS custom properties (`tokens.css` / `components.css` / `utilities.css` / `token-shim.css`) + SolidJS `shells` / `controls` |
| Web (Editor Mode) | 1 | `@chronista-club/creo-ui-editor-host` | [npmjs.com](https://www.npmjs.com/package/@chronista-club/creo-ui-editor-host) | Editor Mode SolidJS runtime (`EditorHostProvider` / `EditorLayer` / `bind` / Editor Link) |
| Web (Layout / Icons / Frame) | 1 | `creo-ui-{layout,icons-web,frame}` (`@chronista-club/*`) | npmjs.com | 2D Pane layout engine・Iconify Solid adapter・3D Frame / FLIP / spring / timeline |
| Web (Rhythm) | 1 | `@chronista-club/creo-ui-rhythm` | [npmjs.com](https://www.npmjs.com/package/@chronista-club/creo-ui-rhythm) | 共通拍動（BPM）・Presence 入退場・`PresenceStage` |
| Apple (iOS 17+ / macOS 14+ / watchOS 10+ / tvOS 17+) | 1 | `CreoUI` | SPM (GitHub repo 直接参照) | SwiftUI `Color` / `CreoUITokens` / `CreoTheme` (8 theme) / `.creoText()` / 基本 component |
| Rust (Tokens / TUI / egui) | 1 | `creo-ui` | [crates.io](https://crates.io/crates/creo-ui) / GitHub | `pub const` 定義 + `CreoTheme` (8 theme) + `ratatui` / `egui` opt-in features |
| Rust (Native Desktop GPUI) | 1 | `creo-ui-gpui` | GitHub (`packages/gpui`) | GPUI 0.3 (Metal / DirectX 11, Apache-2.0) 8 テーマ + 15 ネイティブプリミティブ |
| Svelte | 2 | `@chronista-club/creo-ui-svelte` (予定) | 未リリース — 現状は CSS 層 (`tokens.css` / `components.css`) をそのまま利用 | 薄い wrapper (予定) |

## Consumer 向け: 使い方

### Web (`creo-memories`, `vantage-point`, `fleetstage`, `go-fast-packing` 等)

```bash
bun add @chronista-club/creo-ui
```

```ts
import '@chronista-club/creo-ui/tokens.css'
import '@chronista-club/creo-ui/components.css'
```

詳細は [`packages/core/README.md`](./packages/core/README.md) および [`packages/editor-host/README.md`](./packages/editor-host/README.md) を参照してください。

### Apple (SwiftUI)

```swift
dependencies: [
    .package(url: "https://github.com/chronista-club/creo-ui.git", branch: "main"),
]
```

```swift
import CreoUI
Text("Creo")
    .foregroundColor(.colorBrandPrimary)
    .padding(CreoUITokens.spacingM)
```

詳細は [`packages/swift/README.md`](./packages/swift/README.md) を参照してください。

### Rust (`creo-ui` / `creo-ui-gpui`)

```toml
[dependencies]
creo-ui = { git = "https://github.com/chronista-club/creo-ui.git" }
```

```rust
use creo_ui::{tokens, CreoTheme};
let brand = tokens::COLOR_BRAND_PRIMARY;
let theme = CreoTheme::MINT_DARK;
```

詳細は [`packages/rust/README.md`](./packages/rust/README.md) および [`packages/gpui/README.md`](./packages/gpui/README.md) を参照してください。

## アーキテクチャと 3 本柱

```
protocol/themes/*.kdl  (Creo Theme Protocol v1 — 5-color palette & role SSOT)
       │  scripts/compile-protocol.ts (transforms/protocol-compiler.ts)
       ▼
tokens/**/*.json  (W3C DTCG SSOT — 5-tier convention: xs / s / m / l / xl)
       │
       ▼
Style Dictionary v5
  ├─ transforms/config.web.ts   ──► packages/core/dist/tokens.css (gitignore, npm publish 成果物)
  ├─ transforms/config.swift.ts ──► packages/swift/Sources/CreoUI/Generated/{Tokens,Themes}.swift (git commit)
  └─ transforms/config.rust.ts  ──► packages/rust/src/generated/{tokens,themes}.rs (git commit)
```

1. **視覚的定数の SSOT** — `tokens/**/*.json` (DTCG) から Web / Apple / Rust の 3 プラットフォームへ生成・配布。
**共有アイコン**: `icons/catalog.json` + `icons/svg/` が意味名と Phosphor の絵柄の正本。
`bun run build:icons` で Web / Swift / GPUI の同じ素材へ生成する（[設計](./docs/design/shared-icon-catalog.md)）。
Swift は repo root の SPM manifest から revision 固定でも導入可能。

2. **Editor Mode protocol** — アプリ共通・Content 非侵襲の調整卓仕様（[docs/design/03-app-editor.md](./docs/design/03-app-editor.md), [docs/design/editor-mode.md](./docs/design/editor-mode.md)）。
3. **Web reference runtime (`@chronista-club/creo-ui-editor-host`) & Tier 1 Native Primitives** — SolidJS 2.0 実装の `editor-host` と、SwiftUI (`CreoUI`)・GPUI 0.3 (`creo-ui-gpui`) の基本部品層を保守。

## Theme system

4 family × light/dark = **8 theme** を内蔵しています。`:root` default は **Mint Dark** です:

| family | light | dark (★=default) | brand |
|---|---|---|---|
| Creo | `mint-light` | **`mint-dark`** ★ | mint green |
| 空 (Sora) | `sora-light` | `sora-dark` | sky blue |
| Contrast / Paradox | `contrast-light` | `contrast-dark` | purple × pink × cyan |
| Old School | `oldschool-light` | `oldschool-dark` | teal × orange |

Web は `[data-theme="{id}"]` で切り替え（`.dark` / `[data-theme="dark"]` = `mint-dark`、`[data-theme="light"]` = `mint-light` 後方互換、未指定かつ OS が light なら `mint-light`）。トークン値は OKLCH で保持し、Swift / Rust は flat 定数（`mint-dark`）と 8 プリセットの `CreoTheme` 構造体を生成します。

## 開発・検証

常駐設計・運用ルールの単一正本は [`AGENTS.md`](./AGENTS.md)、設計文書索引は [`docs/README.md`](./docs/README.md) を参照してください。

```bash
bun install             # 依存関係のインストール
bun run health          # 高速セルフチェック (<0.2s: 指示書・リンク切れ・Rust 版・生成物鮮度・:root 閾値)
bun run build           # 全 platform 向けに token を再生成 (web + swift + rust)
bun run build:packages  # 各 Web パッケージの JS・型・CSS を生成
bun run typecheck       # TS 型検査 (packages + component tests + scripts/transforms)
bun run lint            # Biome lint & format 検査
bun run test:runtime    # Editor Host / Layout / Core / Vision / Frame の単体テスト
bun run test:components # Vitest + SolidJS + happy-dom によるコンポーネント契約テスト
bun run test:transforms # Token pipeline 不変条件テスト
bun run test:packages   # npm pack tarball の単独導入・型検査・Vite build・locked 再導入検査
bun run check:drift     # apps/site の specifier / .creo-* / var(--*) / data-* 静的照合

# Rust (Rust 1.100.1)
(cd packages/rust && cargo test --features ratatui && cargo test --features egui)
(cd packages/gpui && cargo deny check licenses && cargo test --lib)

# Swift (GitHub Actions では回さないためローカル Mac で実行)
mise run ci:swift
```

## License

Apache-2.0 — [LICENSE](./LICENSE) を参照してください。
