# creo-ui Documentation

`creo-ui` Design System の設計文書（ADR / Design）・コントリビューション規約・マイグレーションガイドの索引です。Living Documentation 原則に基づき、コードと同じ PR で同期します。

常駐運用ルールの正本は [`AGENTS.md`](../AGENTS.md)、全体概要は [`README.md`](../README.md)、変更履歴は [`CHANGELOG.md`](../CHANGELOG.md) を参照してください。

## 🧭 Consumer Agent 向け入口ガイド（最初に読む）

- [`guide/00-agent-entry.md`](./guide/00-agent-entry.md) — **1 枚地図**: 設計哲学（図と地・Token SSOT・5-tier）・Principal Layout Shells・全 12 パッケージ早見表・やりがちな NG 集
- [`guide/creo-inspector.md`](./guide/creo-inspector.md) — **最新 Editor Mode & Inspector ガイド**: 3 層構造（App View `.controls()` / `editor-host` → KDL×Luau Deck → `InspectorPane` / `CreoRack` ROOT / One-Tap Live / 1 タブ = 1 バンク / Review 2 層ピッカー）

## Living Documentation の 3 正本

| 正本 | 役割 | 機械検証 |
|---|---|---|
| `tokens/**/*.json` | W3C DTCG トークン SSOT（Web / Swift / Rust 生成元） | `bun run test:transforms` / CI Token diff |
| `apps/site/src/pages/` | コンポーネント仕様（Props / Token reference / A11y / Live preview）の単一正本 | `bun run check:drift` / `apps/site` `tsc --noEmit` |
| `docs/design/*.md` | アーキテクチャ設計判断（How & Why / やってはいけない） | `bun run health`（リンク整合） |

## Document Map

### 🏗 Core Architecture & Governance
- [`design/support-tiers.md`](./design/support-tiers.md) — Support Tier 段階設計（Tier 1: Web SolidJS / Swift / Rust、Tier 2: Svelte）
- [`design/release-flow.md`](./design/release-flow.md) — `nightly → main` 昇格と `release-tag.yml`（npm OIDC Trusted Publishing）による自動出荷フロー
- [`design/01-runtime-verification.md`](./design/01-runtime-verification.md) — Bun runtime test と Vitest + Solid component 契約テストの構成
- [`design/02-package-install.md`](./design/02-package-install.md) — `npm pack` tarball 単独導入検査と配布パッケージ軽量化契約
- [`design/identity.md`](./design/identity.md) — `creo-ui` と認証・テナント責務（Creo ID）の境界
- [`design/stack-adr.md`](./design/stack-adr.md) — 技術スタック ADR（SolidJS 2.0 / Bun / Style Dictionary v5 / 自作 motion / MediaPipe）

### 🎨 Tokens, Typography & CSS Layers
- [`design/theme-system.md`](./design/theme-system.md) — 8 テーマ（4 family × light/dark）・OKLCH パレット・3 プラットフォーム出力
- [`design/shared-icon-catalog.md`](./design/shared-icon-catalog.md) — Phosphor 共通意味名と Web / Swift / GPUI のベクター素材正本
- [`design/swift-rhythm.md`](./design/swift-rhythm.md) — creo-rhythm presence の Swift 時間軸・Reduce Motion
- [`design/typography-system.md`](./design/typography-system.md) — Mode-based typography（app / read / editor / terminal）と `--typography-scale`
- [`design/utility-layer.md`](./design/utility-layer.md) — 最小レイアウト utility 層（`.cu-*`）の境界設計
- [`design/tailwind-interop.md`](./design/tailwind-interop.md) — Tailwind CSS との非ブリッジ方針と段階移行

### 🎛 Editor Mode & Spatial / Layout / Native Engines
- [`design/03-app-editor.md`](./design/03-app-editor.md) — アプリ共通 Editor パネル・明示 picking・差分リセット契約
- [`design/editor-mode.md`](./design/editor-mode.md) — Editor Mode protocol 原則（Content 非侵襲・Target × Control 分離）
- [`design/editor-link.md`](./design/editor-link.md) — WebSocket Editor Link（外部ホスト / VP daemon との双方向状態同期）
- [`design/principal-layout.md`](./design/principal-layout.md) — Principal Layout（Edge Ring + `CURail` / `CUPageShell` / `CUEdgeShell` / `CUFacetGrid`）
- [`design/layout-engine.md`](./design/layout-engine.md) — 2D Pane レイアウトエンジン（`@chronista-club/creo-ui-layout`）と `PaneStage`
- [`design/frame-system.md`](./design/frame-system.md) — 3D Frame system（`@chronista-club/creo-ui-frame`：FLIP / spring / timeline）
- [`design/rhythm.md`](./design/rhythm.md) — 共通拍動・Presence・`PresenceStage`（`@chronista-club/creo-ui-rhythm`）
- [`design/creo-character.md`](./design/creo-character.md) — `CreoPersona` v1・`CharacterType` カタログ描画・直交感情/存在/注意軸・Solid 編集 UI（`@chronista-club/creo-character`）
- [`design/vision-input.md`](./design/vision-input.md) / [`design/vision-cross-platform.md`](./design/vision-cross-platform.md) — MediaPipe + One-Euro Filter によるオンデバイス Vision 入力
- [`design/04-gpui-native-layer.md`](./design/04-gpui-native-layer.md) — 純 Rust ネイティブデスクトップ GUI 部品層（`creo-ui-gpui` / GPUI 0.3）
- [`design/05-creo-inspector.md`](./design/05-creo-inspector.md) — 単体ネイティブ Inspector（`creo-inspector`）と LNX（ROTO / nanoKONTROL2）・Luau・VP `wire` 統合
- [`guide/creo-inspector.md`](./guide/creo-inspector.md) — `creo-inspector` の起動・物理機材連携・Luau カスタマイズ手順

### 🛠 Contributing & Migration
- [`contributing.md`](./contributing.md) — 5-tier convention、トークン追加・改名チェックリスト、Chrome `:root` 閾値ガード
- [`migration/v0.14-to-v0.18.md`](./migration/v0.14-to-v0.18.md) — 5-tier (`xs/s/m/l/xl`) 統一マイグレーション記録
- [`migration/from-legacy-css.md`](./migration/from-legacy-css.md) — 旧 CSS から `tokens.css` + `token-shim.css` への段階移行ガイド

## 関連リンク
- npm: [@chronista-club/creo-ui](https://www.npmjs.com/package/@chronista-club/creo-ui) / [@chronista-club/creo-ui-editor-host](https://www.npmjs.com/package/@chronista-club/creo-ui-editor-host)
- crates.io: [creo-ui](https://crates.io/crates/creo-ui)
