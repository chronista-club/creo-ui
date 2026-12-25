# creo-ui

> Creo エコシステムのためのデザインシステムです。単一の W3C Design Tokens (DTCG) から、Web / Apple / Rust を横断するビジュアルアイデンティティと Editor Mode 基盤を配布します。

**Creo ID** がテナントのアイデンティティ（「誰の空間か」）を表すのに対して、**creo-ui** はビジュアルアイデンティティ（「どう見えるか」）を担います。

> **AI Agent / Consumer 向け入口**: まず [`docs/guide/00-agent-entry.md`](./docs/guide/00-agent-entry.md)（全 12 パッケージ横断の 1 枚地図・設計原則・Shell 選び方）と [`docs/guide/creo-inspector.md`](./docs/guide/creo-inspector.md)（Editor Mode・KDL Deck・`CreoRack`・Review ピッカーガイド）を参照してください。

## 公開パッケージ・安定度・配布台帳（全 12 パッケージ）

Support Tier（約束の強さの段階）の定義と運用は [docs/design/support-tiers.md](./docs/design/support-tiers.md) を参照してください。`release-tag.yml` は `main` マージ時に下記タグ付きパッケージを自動 publish します。

| ディレクトリ | パッケージ / Crate | Tier | 配布先・自動タグ | 公開入口 (`exports` / target) |
|---|---|---|---|---|
| `packages/core` | `@chronista-club/creo-ui` | 1 | [npmjs.com](https://www.npmjs.com/package/@chronista-club/creo-ui) (`web-v*`) | `./tokens.css`, `./components.css`, `./utilities.css`, `./token-shim.css`, `./shells`, `./shells/index.css`, `./controls` |
| `packages/editor-host` | `@chronista-club/creo-ui-editor-host` | 1 | [npmjs.com](https://www.npmjs.com/package/@chronista-club/creo-ui-editor-host) (`editor-host-v*`) | `.` (`EditorHostProvider` / `EditorLayer` / `bind` / `installLink` / `THEME_INFO`) |
| `packages/layout` | `@chronista-club/creo-ui-layout` | 1 | [npmjs.com](https://www.npmjs.com/package/@chronista-club/creo-ui-layout) (`layout-v*`) | `.`（純計算 core、Solid optional peer）、`./solid`（`PaneStage`） |
| `packages/icons` | `@chronista-club/creo-ui-icons` | 1 | [npmjs.com](https://www.npmjs.com/package/@chronista-club/creo-ui-icons) (`icons-v*`) | `.` (`CreoIcon` / `SHARED` 70 種 / `SYSTEM`), `./registry/{status,editor,brand,motion,flag,emoji,filetype}` |
| `packages/frame` | `@chronista-club/creo-ui-frame` | 1 | [npmjs.com](https://www.npmjs.com/package/@chronista-club/creo-ui-frame) (`frame-v*`) | `.`, `./frame`, `./motion`, `./timeline`（3D Frame / FLIP / spring / timeline） |
| `packages/rhythm` | `@chronista-club/creo-ui-rhythm` | 1 | [npmjs.com](https://www.npmjs.com/package/@chronista-club/creo-ui-rhythm) (`rhythm-v*`) | `.` / `./core`, `./solid`（共通拍動 BPM・Presence 入退場・`PresenceStage`） |
| `packages/character` | `@chronista-club/creo-character` | 1 | [npmjs.com](https://www.npmjs.com/package/@chronista-club/creo-character) (`character-v*`) | `.` / `./core`, `./three`, `./solid`, `./styles.css`（`CreoPersona` v1） |
| `packages/vision` | `creo-ui-vision` | 実験 | 未公開（workspace 専用） | MediaPipe + One-Euro Filter + `<VisionProvider>` |
| `packages/swift` | `CreoUI` (SPM) | 1 | GitHub root `Package.swift` | SwiftUI 12 テーマ `CreoTheme` / `CreoUITokens` / Principal Shells / `CUPinnableTabBar` / 70 アイコン |
| `packages/rust` | `creo-ui` | 1 | [crates.io](https://crates.io/crates/creo-ui) (`rust-v*`) | zero-dep `tokens` + 12 `CreoTheme` + opt-in `kdl` feature |
| `packages/gpui` | `creo-ui-gpui` | 1 | GitHub (`packages/gpui`) | GPUI 0.3 (Metal / DirectX 11) 12 テーマ + `CreoEdgeShell` / `CreoRack` / 15+ プリミティブ |
| `packages/inspector` | `creo-ui-inspector` | 1 | GitHub (`packages/inspector`) | 埋め込み共通 `InspectorPane` + 単体 `creo-inspector` + KDL×Luau Deck + LNX 連携 |

> CSS のみを必要とする他フレームワーク（Svelte 等 Support Tier 2）は `@chronista-club/creo-ui/tokens.css` と `@chronista-club/creo-ui/components.css` をそのまま利用できます。

## Consumer 導入ステップ（段階的採用ガイド）

### 1. Web: CSS-only → Solid Controls & Shells → Layout → Editor Mode

```bash
# Step 1: 必須トークン + 35+ コンポーネント CSS (+ 任意で Solid Shells / Controls)
bun add @chronista-club/creo-ui

# Step 2 (任意): 2D ペイン分割エンジン（純計算 core のみなら solid-js 不要）
bun add @chronista-club/creo-ui-layout

# Step 3 (任意): Editor Mode ランタイム・共通アイコン・モーション・キャラクター
bun add @chronista-club/creo-ui-editor-host @chronista-club/creo-ui-icons
```

```tsx
// 1) CSS 層（全 Web consumer 共通）
import '@chronista-club/creo-ui/tokens.css'
import '@chronista-club/creo-ui/components.css'
import '@chronista-club/creo-ui/utilities.css' // 任意: .cu-row / .cu-col / .cu-wrap / .cu-gap-*

// 2) SolidJS 2.0 Controls & Shells（WAI-ARIA・キーボード操作・状態機械内蔵）
import {
  CUButton,
  CUDialog,
  CUTabs,
  CUPinnableTabBar,
  CUToastRegion,
  createToaster,
} from '@chronista-club/creo-ui/controls'
import { CUEdgeShell, CURail } from '@chronista-club/creo-ui/shells'
import '@chronista-club/creo-ui/shells/index.css'

// 3) Editor Mode（bind 中心の調整パラメータ公開・Headless EditorLayer）
import { EditorHostProvider, EditorLayer, bind, number, signalTarget } from '@chronista-club/creo-ui-editor-host'
```

詳細は [`packages/core/README.md`](./packages/core/README.md) および [`packages/editor-host/README.md`](./packages/editor-host/README.md) を参照してください。

### 2. Apple (SwiftUI — macOS 14+ / iOS 17+ / tvOS 17+ / watchOS 10+)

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

### 3. Rust (`creo-ui` / `creo-ui-gpui` / `creo-ui-inspector`)

```toml
[dependencies]
creo-ui = "0.15"
```

```rust
use creo_ui::{tokens, CreoTheme};
let brand = tokens::COLOR_BRAND_PRIMARY;
let theme = CreoTheme::MINT_DARK;
```

詳細は [`packages/rust/README.md`](./packages/rust/README.md)・[`packages/gpui/README.md`](./packages/gpui/README.md)・[`packages/inspector/README.md`](./packages/inspector/README.md) を参照してください。

## アーキテクチャと 3 本柱

```text
protocol/themes/*.kdl  (Creo Theme Protocol v1 — 6 families × 5-color palette & role SSOT)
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

1. **視覚的定数の SSOT** — `protocol/themes/*.kdl` と `tokens/**/*.json` (DTCG) から Web / Apple / Rust の 3 プラットフォームへ生成・配布します。共有アイコンは `icons/catalog.json` + `icons/svg/` を正本とし、`bun run build:icons` で Web / Swift / GPUI の同一素材へ生成します（[設計](./docs/design/shared-icon-catalog.md)）。
2. **Editor Mode protocol** — アプリ共通・Content 非侵襲の調整卓仕様です（[docs/design/03-app-editor.md](./docs/design/03-app-editor.md), [docs/design/editor-mode.md](./docs/design/editor-mode.md)）。
3. **Tier 1 Web / Native Primitives** — SolidJS 2.0（`shells` / `controls` / `editor-host` / `layout`）、SwiftUI（`CreoUI`）、GPUI 0.3（`creo-ui-gpui` / `creo-ui-inspector`）の基本部品層を一体で保守します。

## Theme system（6 ファミリー × Light/Dark = 12 テーマ）

`protocol/themes/*.kdl` の 5 色パレットから **12 theme** を導出して内蔵しています。`:root` default は **Mint Dark** です:

| Family | Light | Dark (★=default) | Palette character |
|---|---|---|---|
| Creo | `mint-light` | **`mint-dark`** ★ | mint green × teal × lavender |
| Sora | `sora-light` | `sora-dark` | sky emerald × soft sunlight |
| Contrast | `contrast-light` | `contrast-dark` | cobalt × magenta × cyan |
| Old School | `oldschool-light` | `oldschool-dark` | retro teal × olive × vivid orange |
| Tale | `tale-light` | `tale-dark` | deep slate × sage × warm terracotta |
| Ichimi | `ichimi-light` | `ichimi-dark` | plum × deep violet × rose × mist slate |

Web は `[data-theme="{id}"]` で切り替えます（`.dark` / `[data-theme="dark"]` = `mint-dark`、`[data-theme="light"]` = `mint-light` 後方互換、未指定かつ OS が light なら `mint-light`）。トークン値は OKLCH で保持し、Swift / Rust は flat 定数（`mint-dark`）と 12 プリセットの `CreoTheme` 構造体を生成します。

## 開発・検証

常駐設計・運用ルールの単一正本は [`AGENTS.md`](./AGENTS.md)、設計文書索引は [`docs/README.md`](./docs/README.md) を参照してください。

```bash
bun install             # 依存関係のインストール
bun run health          # 高速セルフチェック (<0.2s: 指示書・リンク切れ・Rust 版・生成物鮮度・:root 閾値)
bun run build           # 全 platform 向けに token / icon を再生成 (web + swift + rust)
bun run build:packages  # 各 Web パッケージの JS・型・CSS を生成
bun run typecheck       # TS 型検査 (packages + component tests + scripts/transforms)
bun run lint            # Biome lint & format 検査
bun run test:runtime    # Editor Host / Layout / Core / Vision / Frame / Rhythm / Character 単体テスト
bun run test:components # Vitest + SolidJS + happy-dom によるコンポーネント契約テスト
bun run test:transforms # Token pipeline & Theme Protocol 不変条件テスト
bun run test:packages   # npm pack tarball の単独導入・locked 再導入・Solid 無し layout core 検査
bun run check:drift     # site + README + docs/guide の specifier / .creo-* / .cu-* / var(--*) 静的照合

# Rust (Rust 1.100.1)
(cd packages/rust && cargo test && cargo test --features kdl)
(cd packages/gpui && cargo test --lib)
(cd packages/inspector && cargo test --lib --no-default-features)

# Swift (GitHub Actions では回さないためローカル Mac で 4 SDK 型検査込み実行)
mise run ci:swift
```

## License

Apache-2.0 — [LICENSE](./LICENSE) を参照してください。
