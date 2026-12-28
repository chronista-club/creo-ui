# creo-ui

> **Agent クイック入口**: Web / Apple / Rust 横断の全体地図と設計原則は [`docs/guide/00-agent-entry.md`](../../docs/guide/00-agent-entry.md) を参照してください。

creo-ui の Web 向け Design Token + Component 配布パッケージ。

Creo ecosystem (creo-memories / vantage-point / fleetstage 他) の Web app に、共通の **色 / 余白 / typography / radius / shadow** を **CSS custom properties** + **class-based component CSS** + **SolidJS shells / controls** として提供。

単一の W3C Design Tokens (DTCG) から Style Dictionary v5 で生成され、どの consumer から読み込んでも Creo の **視覚的一貫性** が保たれる (Apple SPM / Rust crate も同 token SSOT から派生)。

## Install

```bash
bun add @chronista-club/creo-ui
# or
npm install @chronista-club/creo-ui
# or
pnpm add @chronista-club/creo-ui
```

> npm 上の package 名は **`@chronista-club/creo-ui`** (scoped、v0.24.4 で scope 化)。
> unscoped の `creo-ui` は存在しない (404 になる)。

## Quick start (3 行)

```ts
import '@chronista-club/creo-ui/tokens.css'      // CSS variable + 12 theme + reduced-motion guard
import '@chronista-club/creo-ui/components.css'  // 35+ component (button / input / tabs / dialog / toast 等)

document.documentElement.dataset.theme = 'mint-dark'  // optional、 default は mint-dark
```

これで `:root` に **350+ CSS 変数** + 35+ component class が usable に。

### 公開サブパス (`exports`)

`@chronista-club/creo-ui` はルート `.` ではなく明示サブパスを公開しています:
- `./tokens.css` — 必須トークン変数 + 12 テーマ
- `./components.css` — 35+ コンポーネント CSS（Tier 1 / Tier 2 共通 public API）
- `./utilities.css` — 並び調整ユーティリティ（`.cu-row` / `.cu-col` / `.cu-wrap` / `.cu-center` / `.cu-between` / `.cu-gap-{xs..xl}`）
- `./token-shim.css` — 下流移行互換変数（現役 47 変数）
- `./shells` + `./shells/index.css` — SolidJS 2.0 Principal Layout Shells (`CUEdgeShell` / `CURail` / `CUPageShell` / `CUFacetGrid`)
- `./controls` — SolidJS 2.0 Controls (`CUButton` / `CUPillGroup` / `CUTabs` / `CUPinnableTabBar` / `CUDialog` / `CUToast` / `CUToastRegion` / `createToaster`)

## 安定性 (public API)

`components.css` の class 名 (`.creo-*`) / data 属性 (`data-variant` / `data-size` 等) / CSS variable 名 (`--color-*` 等) は **public API** — 破壊的変更は semver + migration doc で扱う (v0.14→v0.18 の 5 tier rename が運用実績。[`docs/migration/v0.14-to-v0.18.md`](https://github.com/chronista-club/creo-ui/blob/main/docs/migration/v0.14-to-v0.18.md))。Svelte 等 **Support Tier 2 framework の wrapper はこの層を土台にする** ([docs/design/support-tiers.md](https://github.com/chronista-club/creo-ui/blob/main/docs/design/support-tiers.md) ST-3)。SolidJS shells / controls の内部 class (CSS Modules hashed) は契約外。

## Token catalog — 5 tier convention (v0.17.0 token / v0.18.0 attribute、 完全統一)

すべての dimension scale token + component attribute は **`xs / s / m / l / xl` の 5 tier** に統一。 `sm/md/lg` Tailwind 流命名は **完全廃止** (廃止 history は [`docs/migration/v0.14-to-v0.18.md`](https://github.com/chronista-club/creo-ui/blob/main/docs/migration/v0.14-to-v0.18.md))。

### Dimension scale (5 tier)

| Category | Keys | 例 |
|---|---|---|
| `spacing.*` | `xs / s / m / l / xl` (4/8/16/24/32 px) | sibling 間 gap、 card 内側 padding |
| `margin.*` | `xs / s / m / l / xl` (8/12/16/40/64 px) | block 間 rhythm、 section break |
| `radius.*` | `none / xs / s / m / l / xl / full` | 4/8/12/20/28 px + special |
| `shadow.*` | `none / s / m / l / xl` | elevation (cards / popovers / modals) |
| `typography.size.*` | `xs / s / m / l / xl` (12/14/16/18/20 px) | body text |
| `typography.display.*` | `xs / s / m / l / xl` (24/32/44/56/72 px) | hero / heading |
| `typography.icon.*` | `xs / s / m / l / xl` (16/24/40/64/96 px) | icon font-size |

### Layout primitives (v0.15+)

| Token | Keys | 用途 |
|---|---|---|
| `layout.container.*` | `xs / s / m / l / xl` (480/640/768/1024/1280 px) | page max-width |
| `layout.grid.col-min-*` | `xs / s / m / l / xl` (120/160/220/280/320 px) | auto-fit grid minmax |
| `layout.gap.*` | `tight / sibling / section / page` (semantic alias) | gap between elements |
| `layout.target.*` | `tap / focus / hit` (44/32/24 px) | a11y minimum size |

### Color (12 theme + semantic)

| Token | Keys |
|---|---|
| `color.brand.*` | `primary / primary-hover / primary-active / primary-subtle / secondary / secondary-hover / secondary-active / secondary-subtle / tertiary / tertiary-hover / tertiary-active / tertiary-subtle` |
| `color.semantic.*` | `success / warning / error / info`（各 `-hover / -active / -subtle / -text` あり） |
| `color.surface.*` | `bg-base / bg-subtle / bg-emphasis / surface / border / border-subtle / scrim / scrim-modal` |
| `color.text.*` | `primary / secondary / tertiary / disabled / inverse` |
| `color.themes.*` | 12 theme palettes (`mint-*` / `sora-*` / `contrast-*` / `oldschool-*` / `tale-*` / `ichimi-*`) |

theme 切替は `[data-theme="<id>"]` attribute で。 詳細は [`docs/design/theme-system.md`](https://github.com/chronista-club/creo-ui/blob/main/docs/design/theme-system.md)。

### Typography family

| Token | Default | 用途 |
|---|---|---|
| `typography.family.sans` (`--typography-family-sans`) | `'Gen Interface JP', 'UDEV Gothic 35NF', sans-serif` | 唯一の root font stack（UI テキスト + 等幅数字・Nerd icon glyph 供給。旧 `family.{app, read, editor*, terminal, mono*, display, icon}` は廃止） |

## Usage 例

### CSS で 5 tier convention の token を使う

```css
.my-card {
  /* spacing は xs / s / m / l / xl */
  padding: var(--spacing-m);
  gap: var(--spacing-s);

  /* radius も 5 tier (+ none / full) */
  border-radius: var(--radius-m);

  /* shadow も 5 tier (+ none) */
  box-shadow: var(--shadow-s);

  /* typography size も 5 tier */
  font-size: var(--typography-size-m);
  font-family: var(--typography-family-sans);
  color: var(--color-text-primary);
  background: var(--color-surface-surface);
}

.my-hero {
  font-size: var(--typography-display-l);
  font-weight: var(--typography-weight-semibold);
}
```

### Component class で component を使う

```html
<!-- Button -->
<button class="creo-btn" data-variant="primary">Save</button>
<button class="creo-btn" data-variant="ghost" data-size="s">Cancel</button>

<!-- Card with composition -->
<article class="creo-card" data-padding="m">
  <h2>Title</h2>
  <p>...</p>
</article>

<!-- Layout primitives (v0.15+) -->
<div class="creo-container" data-size="m">
  <div class="creo-grid" data-cols="3" data-gap="m">
    <article class="creo-card" data-padding="m">A</article>
    <article class="creo-card" data-padding="m">B</article>
    <article class="creo-card" data-padding="m">C</article>
  </div>
</div>
```

全 component の live catalog と Props / Token reference は公式 site（[`apps/site/src/pages/Components/`](../../apps/site/src/pages/Components/)）を参照。

### SolidJS Controls (`@chronista-club/creo-ui/controls`)

CSS クラスだけでは完結しない WAI-ARIA ID 自動結線・roving `tabindex`・状態不変条件を内包した SolidJS 2.0 プリミティブ群です。

```tsx
import {
  CUButton,
  CUDialog,
  CUTabs,
  CUTabList,
  CUTab,
  CUTabPanel,
  CUPinnableTabBar,
  CUToastRegion,
  createPinnableTabState,
  createToaster,
} from '@chronista-club/creo-ui/controls'

// 1. CUButton — polymorphic (as / href / button) + disabled/loading 発火ガード
<CUButton variant="primary" loading={saving()} onClick={save}>保存</CUButton>

// 2. CUTabs — Compound / items 両対応・横/縦 orientation・keep-mounted / lazy / unmount
<CUTabs defaultValue="general" variant="underline">
  <CUTabList aria-label="設定">
    <CUTab value="general">General</CUTab>
    <CUTab value="tokens">Tokens</CUTab>
  </CUTabList>
  <CUTabPanel value="general">...</CUTabPanel>
  <CUTabPanel value="tokens" mountMode="lazy">...</CUTabPanel>
</CUTabs>

// 3. CUPinnableTabBar — ピン留め × N + 未ピン追従プレビュー × 1 + 閉じる（Swift 版と同型）
const tabs = createPinnableTabState({ pinnedIDs: ['a.ts'], previewID: 'b.ts' })
<CUPinnableTabBar
  items={tabs.orderedIDs().map((id) => ({ id, title: id, isPinned: tabs.isPinned(id) }))}
  activeID={tabs.activeID()}
  onSelect={tabs.focus}
  onTogglePin={tabs.togglePin}
  onPin={tabs.pin}
  onClose={tabs.close}
/>

// 4. CUDialog — native <dialog> showModal() 同期・トリガーへのフォーカス復帰・ARIA 自動結線
<CUDialog
  open={confirmOpen()}
  onOpenChange={setConfirmOpen}
  variant="destructive"
  title="削除の確認"
  description="この操作は取り消せません。"
  footer={<CUButton variant="secondary" onClick={() => setConfirmOpen(false)}>キャンセル</CUButton>}
/>

// 5. CUToastRegion + createToaster — Portal 描画・severity 別 role・ホバー中タイマー一時停止
const toaster = createToaster()
<CUToastRegion toaster={toaster} placement="bottom-right" />
toaster.success('保存しました', { title: 'Saved' })
```

> **note**: v0.18 で `data-size` / `data-padding` / `data-elevation` attribute も 5 tier 統一 (`s/m/l`)。 token と attribute の **convention drift は完全解消**。

## A11y — `prefers-reduced-motion` 完全対応 (v0.15+)

14 全 component が `@media (prefers-reduced-motion: reduce)` で transition / transform / animation を停止。 **consumer 側の追加作業なしで** WCAG 2.1 SC 2.3.3 (Animation from Interactions) + SC 2.3.1 (Three Flashes) 準拠。 switch thumb slide / button press / table sort indicator 等の spatial transform もすべて停止する。

## 別 platform 向けパッケージ

同じ token SSOT から:

| Platform | Package |
|---|---|
| Apple (iOS 17+ / macOS 14+ / watchOS 10+ / tvOS 17+) | SPM: `https://github.com/chronista-club/creo-ui` (target `CreoUI`) |
| Rust | [crates.io: `creo-ui`](https://crates.io/crates/creo-ui)（`packages/rust` / `packages/gpui`） |

## Migration

過去 release からの upgrade は [`docs/migration/v0.14-to-v0.18.md`](https://github.com/chronista-club/creo-ui/blob/main/docs/migration/v0.14-to-v0.18.md) を参照。 v0.17 以降は **5 tier convention 安定保証** (sm/md/lg 由来の rename はこれ以上発生しない設計)。

## License

[Apache-2.0](https://github.com/chronista-club/creo-ui/blob/main/LICENSE)
