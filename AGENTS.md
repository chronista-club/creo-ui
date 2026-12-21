# AGENTS.md — `creo-ui` 常駐ガイド

## 1. 本質とパッケージ構成（命名非対称）
`creo-ui` は単一の W3C DTCG トークン（`tokens/**/*.json`）から **Web（SolidJS 2.0 + CSS）・Apple（SwiftUI）・Rust（TUI / egui / GPUI 0.3）** へ視覚定数と Editor Mode（`docs/design/03-app-editor.md`）を配布する Design System。

| ディレクトリ | パッケージ名 | tag / 役割 |
|---|---|---|
| `packages/core` | `@chronista-club/creo-ui` | **`web-v*`**（dir 名は `core`、tag・`publish-web.yml`・`build:web` は `web`） |
| `packages/editor-host` | `@chronista-club/creo-ui-editor-host` | `editor-host-v*`（Editor Mode SolidJS runtime） |
| `packages/layout` | `@chronista-club/creo-ui-layout` | `layout-v*`（2D Pane layout + Solid `PaneStage`） |
| `packages/icons-web` | `@chronista-club/creo-ui-icons-web` | `icons-web-v*`（Iconify Solid adapter） |
| `packages/frame` | `@chronista-club/creo-ui-frame` | `frame-v*`（3D Frame / FLIP / spring / timeline） |
| `packages/rhythm` | `@chronista-club/creo-ui-rhythm` | `rhythm-v*`（共通拍動・Presence・`PresenceStage`） |
| `packages/character` | `@chronista-club/creo-character` | `character-v*`（`CreoPersona` v1・Three.js/SVG・Solid エディタ） |
| `packages/vision` | `creo-ui-vision` | 未公開（MediaPipe + One-Euro Filter） |
| `packages/swift` | `CreoUI` (SPM) | root `Package.swift`（8 theme + SwiftUI 基本部品） |
| `packages/rust` | `creo-ui` (crates.io) | `rust-v*`（`tokens` + 8 `CreoTheme` + `ratatui` / `egui`） |
| `packages/gpui` | `creo-ui-gpui` | GPUI 0.3 GUI 部品層（`docs/design/04-gpui-native-layer.md`） |
| `packages/inspector` | `creo-ui-inspector` | 単体 GPUI Inspector `creo-inspector`（`docs/design/05-creo-inspector.md`） |

## 2. 生成物・下流互換の不変条件
- **SSOT**: テーマは **`protocol/themes/*.kdl`**（Creo Theme Protocol v1: 5 色パレット `c1..c5` + `roles` → `bun run build` 先頭で `tokens/color/themes/*.json` へ自動コンパイル、`docs/design/theme-designer.md`）、それ以外の定数トークンは **`tokens/**/*.json`**（3 階層まで、5-tier `xs/s/m/l/xl`）。生成物は手編集禁止。
- **生成物コミット非対称**: `tokens/color/themes/*.json`・Swift (`packages/swift/Sources/CreoUI/Generated/`)・Rust (`packages/rust/src/generated/`) は **git commit 必須**。`protocol/` または `tokens/` 変更時は必ず **repo root** で `bun run build` を回して差分を commit する。Web `packages/*/dist/` は gitignore。
- **Rust `include!()` / Chrome `:root` 制約**: `packages/rust/src/generated/*.rs` に `#![...]` や `//!` を出すと構文エラーになる（`transforms/config.rust.ts`）。`tokens.css` の単一 `:root` は Chrome ~150 prop 黙殺閾値を避けるためカテゴリ分割を維持する（`transforms/config.web.ts`）。
- **下流保護境界**: `packages/core/src/token-shim.css`（現役 47 変数）、`tokens.css` の `.dark` alias（`fleetstage`）、`controls` の `type OutlinerNode`（VP）、`editor-host` の `ws-link.ts`（VP daemon）は下流横断確認なしに削除・改名しない。

## 3. 検証・セルフチェック
- **高速セルフチェック (`<0.2s`)**: `bun run health`（`mise run health`）— 指示書・リンク切れ・Rust 版・生成物鮮度・`:root` 閾値を診断。
- **Web**: `bun run typecheck && bun run lint && bun run test:runtime && bun run test:components && bun run build && bun run build:packages && bun run test:transforms && bun run check:drift && bun run check:tweak-vars && bun run check:mediapipe`（配布検査: `bun run test:packages`、site: `cd apps/site && bun x tsc --noEmit`）。
- **Rust (`1.100.1` 統一)**: `(cd packages/rust && cargo test --features ratatui && cargo test --features egui)` / `(cd packages/gpui && cargo test --lib)` / `(cd packages/inspector && cargo test --lib --no-default-features)`。
- **Swift（CI 非実行）**: PR CI では回さないため、`packages/swift`・`tokens/`・`transforms/config.swift.ts` 変更時は手元で `mise run ci:swift` 必須。

## 4. ブランチ・リリース・設計境界
- **二段ブランチ**: `nightly` = 開発 trunk（`<stage>/<slug>` から PR `--base nightly` → squash merge）、`main` = リリース専用。Issue 管理は `creo-memories`（文書・PR・commit は日本語）。
- **手動 `*-v*` tag 厳禁**: 出荷は `nightly` で bump + `CHANGELOG.md` 更新後、`nightly → main` を merge commit で昇格させ `.github/workflows/release-tag.yml`（npm OIDC Trusted Publishing）に自動 tag・publish させる（`docs/design/release-flow.md`）。
- **Editor Mode**: instance 名で呼ばず Content 非侵襲の universal overlay とする（`docs/design/editor-mode.md`）。`editor-host` は SolidJS 専用、`window.creoEditor` は `isLocalhostDev()`（`localhost` / `127.0.0.1` / `[::1]`）既定のみ公開。Platform 約束は `docs/design/support-tiers.md` が正本。
