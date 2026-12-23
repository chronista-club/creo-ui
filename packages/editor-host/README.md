# @chronista-club/creo-ui-editor-host

creo-ui — Editor Mode reference runtime for SolidJS。**Live design surface** として、デザイナ / エンジニア / AI agent が同じ app を rebuild なしで mutate できる paradigm を提供。

- **Target × Control 2 軸直交設計** + `bind()` 1 本で field を宣言
- **DevTools Console REPL** (`window.creoEditor.slider(...)` で即 slider 追加)
- **DOM auto-discover** (既知 CSS 変数を自動 bind)
- **URL shareable state** (`#creo=...` で URL 1 本で共有)
- **Cross-tab sync** (同 origin の複数 tab で values 追従)
- **Export to patch** (JSON / YAML / CSS / CSS-patch の serializer)
- **AI pair design** (claude-in-chrome MCP + `window.creoEditor` で Claude が直接 field 操作)

[docs/design/editor-mode.md](https://github.com/chronista-club/creo-ui/blob/main/docs/design/editor-mode.md) (D-1〜D-12) の protocol を実装。

## v0.5.0 changes (2026-05-06)

### Public type re-exports — consumer が host / config を annotate 可能に

```ts
import type {
  EditorHostConfig,    // <EditorHostProvider config={...}> の型
  EditorShortcut,      // config.shortcut の型 ({ ctrl?, shift?, alt?, meta?, key })
  EditorHost,          // useEditorHost() 戻り値
  EditorHostMcpApi,    // host.mcp の AI agent 向け subset
  EditorField,         // field 宣言用
  EditorFieldType,
  EditorFieldConstraints,
} from '@chronista-club/creo-ui-editor-host'
```

### `exposeConsole` の default が localhost 判定に変更 (consumer-actionable)

> **Behavior change**: 本番ホスト等では `window.creoEditor` を **expose しない** が default に。`isLocalhostDev()`（`location.hostname` が `localhost` / `127.0.0.1` / `[::1]`）のときのみ既定で expose します。

```diff
# v0.4.x — どこでも expose されていた
- <EditorHostProvider />
+ # 現行 — default は isLocalhostDev() に追従 (localhost / 127.0.0.1 / [::1])
+ <EditorHostProvider />                                       // localhost dev only
+ <EditorHostProvider config={{ exposeConsole: true }} />      // 本番ドメイン等でも明示 expose
+ <EditorHostProvider config={{ exposeConsole: false }} />     // localhost でも expose しない (CI 等)
```

AGENTS.md の規定 (`window.creoEditor` を本番で無条件に expose しない) への準拠です。

## インストール

```bash
bun add @chronista-club/creo-ui-editor-host @chronista-club/creo-ui solid-js
```

Peer: `solid-js ^2.0.0`。`@chronista-club/creo-ui/tokens.css` を app で import しておくと、Editor Layer が `--editor-mode-*` / `--color-*` token を consume する。

## Quick start

```tsx
import { createSignal } from 'solid-js'
import '@chronista-club/creo-ui/tokens.css'
import {
  bind,
  cssVarNumberTarget,
  signalTarget,
  editorHostTarget,
  number,
  color,
  select,
  EditorHostProvider,
  EditorLayer,
  useEditorHost,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'

export default function App() {
  return (
    <EditorHostProvider>
      <Main />
      <EditorLayer />
    </EditorHostProvider>
  )
}

function Main() {
  // (1) CSS 変数を slider で編集 (Target: cssVarNumber × Control: number slider)
  const spacing = bind({
    target: cssVarNumberTarget('tokens.spacing.m', '--spacing-m', 16, 'px'),
    control: number({ min: 0, max: 48, step: 1, unit: 'px', variant: 'slider' }),
    placement: { label: 'spacing.md', semantic: 'tool', order: 0 },
  })

  // (2) 自前 signal を color picker で編集
  const [bg, setBg] = createSignal('#73e7aa')
  const cardBg = bind({
    target: signalTarget('card.bg', bg, setBg),
    control: color({ variant: 'picker' }),
    placement: { label: 'BG', semantic: 'tool', order: 1 },
  })

  // (3) theme mode を segmented control で切替
  const host = useEditorHost()
  const theme = bind({
    target: editorHostTarget('theme.mode', host, 'mint-dark'),
    control: select(
      ['mint-dark', 'mint-light', 'sora-dark', 'sora-light',
       'contrast-dark', 'contrast-light', 'oldschool-dark', 'oldschool-light'],
      'dropdown',
    ),
    placement: { label: 'テーマ', semantic: 'global', order: -10 },
  })

  return (
    <article
      ref={useEditorSelectable({ binders: [spacing, cardBg] })}
      style={{ padding: `${spacing()}px`, background: cardBg() }}
    >
      <p>spacing = {spacing()}px, bg = {cardBg()}, theme = {theme()}</p>
    </article>
  )
}
```

`Ctrl+Shift+E` で Editor Mode ON。

> **Headless Overlay**: `<EditorLayer />` は画面内に調整パネルを描画せず、選択・ホバー・sibling の **2px アウトライン専用オーバーレイ** として動作します。`bind()` や F2c で登録した field の操作 UI は、Editor Link（`ws://127.0.0.1:32000/link`）経由で外部 `creo-inspector` / `LinkHub` が担当します（詳細は末尾「[Headless EditorLayer と外部 `creo-inspector` 連携](#headless-editorlayer-と外部-creo-inspector-連携)」参照）。

## Live design surface (F1-F5)

### F1. Console REPL — 開発中に console から slider を生やす

`<EditorHostProvider>` が mount されると、DevTools Console で `window.creoEditor` 経由で API が即使える。**rebuild なしで field を追加できる**ので、デザイナとのペアワークで効く。

```js
// DevTools Console で:
creoEditor.slider('--spacing-m', 16, { min: 0, max: 48, unit: 'px' })
creoEditor.picker('--color-brand-primary', '#73e7aa')
creoEditor.flip('app.show-footer', true)
creoEditor.chooser('theme.mode', 'mint-dark', ['mint-dark', 'sora-dark', ...])

creoEditor.fields()            // 現 field list
creoEditor.describe('foo.bar') // 特定 field の meta + current value

// Safe experiment:
const snap = creoEditor.snapshot()
creoEditor.setValue('tokens.spacing.m', 48)   // 試す
creoEditor.restore(snap)                        // 戻す

creoEditor.mode.enable() / disable() / toggle() / is()
creoEditor.help()              // 使い方 print
```

Full form も使える:
```js
creoEditor.bind({
  target: creoEditor.t.cssVarNumber('x', '--my-gap', 16, 'px'),
  control: creoEditor.c.number({ min: 0, max: 48, variant: 'slider' }),
  placement: { label: 'Gap', semantic: 'tool' },
})
```

**Opt-out**: `<EditorHostProvider config={{ exposeConsole: false }}>` / **name 変更**: `config: { consoleName: 'myEditor' }`。

### F2. DOM auto-discover — 既知 CSS 変数を自動 bind

`:root` の computed style から `--color-*` / `--spacing-*` / `--radius-*` / `--typography-size-*` を自動検出、型を infer して slider / picker を一括生成:

```js
creoEditor.autoDiscover()                          // default prefixes
creoEditor.autoDiscover({ prefixes: ['--color-'] }) // 色だけ
```

明示 `bind()` なしで既存 token が全部触れるようになる。

### F2c. 選択駆動の component field — クリックしたものが編集できる

**default で有効**です。Editor Mode（または `pick` 選択モード）中に creo-ui component を選ぶと、
その要素に効いている private tweak var (`--_btn__pad-x` 等) だけが host に register され、Editor Link 経由で外部 `creo-inspector` 等へ通知されます。
`data-editor-fields` の事前仕込みは要りません。

```tsx
// 何も書かなくてよい。切りたいときだけ opt-out する
<EditorHostProvider config={{ discoverComponents: false }}>
```

引き当ての根拠は tweak var の命名規約 1 本です。

```
--_error-boundary__pad-x  →  component: error-boundary  /  knob: pad-x
                             selector : .creo-error-boundary
```

`<component>` は実在する `.creo-<component>` class そのものなので、抽出は `__` で
split するだけで終わります。CSSOM から読むのは fallback だけで `selectorText` は
見ないため、`@media` や state 疑似といった selector 解析の落とし穴がありません。
規約は CI (`bun run check:tweak-vars`) が守ります。

index の構築は初回アクセスまで遅延し、ノブの register は **選択したときだけ**です
(hover や一覧の列挙では何も起きません)。

コンポーネントツリーは Editor Link 経由で外部 `creo-inspector` 側にも配信され、ツリーや画面から 1 つ選ぶと代表要素を引き当ててノブを register し、`<EditorLayer />` が対象に 2px outline を出して視界へ寄せます。

設計の詳細は [docs/design/editor-mode.md](../../docs/design/editor-mode.md) の
「選択駆動の component field 解決 (F2c)」を参照してください。

### F3. Export — 現 state を patch として書き出し

```js
creoEditor.export({ format: 'json' })       // 全 field の JSON
creoEditor.export({ format: 'css-patch' })  // 変更分のみ CSS
creoEditor.export({ format: 'yaml' })       // flat YAML
```

返り値は string のみ (clipboard 操作なし、consumer 側で `copy(out)` 等)。

### F4. URL shareable state

```tsx
<EditorHostProvider config={{
  urlSync: { autoSync: true, autoApply: true, key: 'creo' },
}}>
```

Editor で値を動かすたび `#creo=<base64>` が URL に付く。別 tab / 別 session で URL を開くと editor state が即時復元される。

```js
creoEditor.share()   // 現 URL (更新済) を return
```

### F5. Cross-tab sync (BroadcastChannel)

```tsx
<EditorHostProvider config={{ crossTab: true }}>
```

同 origin の複数 tab で editor values を双方向 sync。デザイナが mobile と desktop の 2 tab で同時確認、slider 操作が両方に反映。

### D-16. Editor Link — host を外の相手と繋ぐ

```tsx
<EditorHostProvider config={{ link: { app: 'Vantage Point' } }}>
```

fields / selection / values / mode / picking / tree を JSON で流し、set / mode / pick / reset / select_node を受けます。URL は固定（`ws://127.0.0.1:32000/link`）なので面の側は設定なし、相手（単体 `creo-inspector` または VP daemon の `LinkHub`）が居なければ静かに待つだけです。相手がそれを何に写すか — 外部 GPUI 調整卓、机の MIDI 機材、AI — は editor-host では決めません。wire の詳細は [docs/design/editor-link.md](../../docs/design/editor-link.md)。

## AI pair design with Claude (claude-in-chrome MCP)

`window.creoEditor` が expose されると、**専用 MCP server なしで** Claude が editor を操作できる:

```js
// Claude が claude-in-chrome MCP の javascript_tool 経由で:
creoEditor.fields()                          // 現 editor state を inspect
creoEditor.slider('--spacing-m', 12, {...}) // 提案値で slider 追加
creoEditor.setValue('tokens.spacing.m', 20) // 直接 値変更
creoEditor.snapshot()                         // 実験前に保存
creoEditor.restore(snap)                      // 気に入らなければ戻す
creoEditor.export({ format: 'css-patch' })   // 最終 diff を取得
```

Claude が screenshot で結果確認 → setValue で微調整 → export で commit 候補を生成、の **rebuild なしデザイン iteration loop**。

## コンセプト: Target × Control の 2 軸

| 軸 | 責務 | factory 例 |
|----|------|-----------|
| **Target** (データ源) | "何をどこから read/write" | `cssVarTarget` / `cssVarNumberTarget` / `signalTarget` / `localStorageTarget` / `ephemeralTarget` / `editorHostTarget` |
| **Control** (UI 操作体系) | "どう編集するか (widget)" | `number` / `color` / `boolean` / `select` / `string` / `readonlyText` |

直交なので、7 × 6 = **42 種の編集体験** を factory 組み合わせだけで作れる。新 Target source (GraphQL / SurrealDB / WebSocket) や新 Control widget (oklch-sliders / gradient stops / bezier) は既存を touch せず追加可能。

```
bind({ target: T, control: C, placement: P })
       └───data───┘└───UI───┘ └──配置──┘
```

## Placement semantic メタデータ (D-2 / D-3)

| Region | Semantic | 用途 |
|--------|----------|------|
| **TOP** | `global` | 全体設定 / 視線の起点 (theme select / shortcut hint) |
| **LEFT** | `source` | 時系列過去 / 参照 |
| **RIGHT** | `tool` | 時系列未来 / ツール (field slider / picker panel) |
| **BOTTOM** | `utility` | ローカル utility (batch / AI chat 等) |

Placement `semantic` は field の分類メタデータとして保持され、Editor Link 等で接続する外部 UI 側でのグルーピングに利用できます。

## Content 非侵襲 (D-6)

`<EditorLayer />` は Headless 2px アウトライン専用オーバーレイとして Content layer の座標・可視性を奪いません:

- `pointer-events: none` 固定（Web 画面上の操作を遮らない）
- Mode OFF で `visibility: hidden` (Content は 100% 通常動作)
- 調整パネル自体は Web 画面に重ねず、外部 `creo-inspector`（Editor Link 経由）で操作
- Mode ON/OFF で Content の DOM / layout / scroll 位置は不変

## Manual toggle のみ (D-7)

- `Ctrl+Shift+E` — Mode 切替 (configurable via `config.shortcut`)
- `Escape` — selection 解除 → Mode OFF の 2 段階退出
- `host.toggle()` / `host.mcp.enable()` — programmatic

自動 ON (hover 等) は存在しない。

## AI agent ready (D-10)

`useEditorHost().mcp` に `listFields` / `getValue` / `setValue` / `mode` / `enable` / `disable` を expose。Phase 2b の `@chronista-club/creo-ui-editor-host-mcp` (予定) がこれを stdio MCP server として公開、Claude 等から直接 field を操作できる。

```tsx
const host = useEditorHost()
host.mcp.setValue('tokens.spacing.m', 24)  // 外部から書換、chain が走る
```

## API Reference

### `<EditorHostProvider config?>`

```tsx
<EditorHostProvider config={{
  shortcut: { ctrl: true, shift: true, key: 'e' },
  localStorageNamespace: 'my-app',
  initialMode: 'off',
  discoverComponents: true,  // F2c、default true。選択した component のノブを出す
}}>
  {children}
</EditorHostProvider>
```

### Target factories

| Factory | 説明 |
|---------|------|
| `cssVarTarget(id, cssVar, initial)` | CSS custom property を string で read/write |
| `cssVarNumberTarget(id, cssVar, initial, unit='px')` | CSS 変数を number + unit で書く (slider と相性◎) |
| `signalTarget(id, accessor, setter)` | SolidJS signal に直結 |
| `localStorageTarget(id, initial, namespace?)` | localStorage に JSON 永続化 |
| `ephemeralTarget(id, initial)` | in-memory + subscribe 対応 |
| `editorHostTarget(id, host, initial)` | host.values に直結 (mcp / subscribe 全部委譲) |

Custom Target は `Target<T>` を満たせば OK:
```ts
interface Target<T> {
  id: string; initial: T
  get(): T; set(value: T): void
  subscribe?(listener: (value: T) => void): () => void
}
```

### Control factories

| Factory | Variant | Kind |
|---------|---------|------|
| `number(opts?)` | `'slider' \| 'input' \| 'stepper'` | number |
| `color(opts?)` | `'picker' \| 'oklch-sliders' \| 'palette'` | color |
| `boolean(opts?)` | `'switch' \| 'checkbox'` | boolean |
| `select(options, variant?)` | `'dropdown' \| 'segmented'` | select |
| `string(variant?)` | `'input' \| 'textarea'` | string |
| `readonlyText()` | — | readonly-text |

### `bind({ target, control, placement })` → `Binder<T>`

```ts
interface Binder<T> extends Accessor<T> {
  set(value: T): void              // host 経由の 2-way sync で書き込み
  readonly id: string
  readonly target: Target<T>
  readonly control: Control<T>
  readonly placement: Placement
  selectable(): (el: HTMLElement) => void  // ref callback
}
```

Accessor として読み、`.set()` で書き、`.selectable()` で selection ref を取る。

### Hooks

| Hook | 用途 |
|------|------|
| `useEditorHost()` | host 直接取得 |
| `useEditorMode()` | `Accessor<'on' \| 'off'>` |
| `useEditorSelection()` | `Accessor<SelectionInfo \| null>` |
| `useEditorHover()` | `Accessor<SelectionInfo \| null>` |
| `useEditorSelectable({ binders, id? })` | `ref={...}` 用 callback。binder 配列から `data-editor-fields` を set |
| `useEditorPicking()` | 「画面から選ぶ」の `active() / toggle() / cancel()`。`EditorLayer` を使わず自前 panel を持つ consumer 向け（click は `active()` の間だけ捕捉、1 つ選ぶと終わる） |

### Theme meta

8 theme (4 family × light/dark) の公式 meta は `creo-ui@0.1.0` に同梱。consumer は `THEME_INFO[themeId]` で取得。

```tsx
import { THEME_INFO, THEME_IDS, DEFAULT_THEME_ID, SWATCH_ROWS } from '@chronista-club/creo-ui-editor-host'
```

## ファイル構成

```
src/
├── index.ts              public API
├── types.ts              internal: EditorField / EditorHost / SelectionInfo
├── host.ts               internal: createEditorHost() core state
├── host.test.ts          19 cases (core)
├── selection.ts          internal: DOM hover/click + ResizeObserver
├── component-id.ts       ⭐ F2c: --_<component>__<knob> の split + class 抽出 (pure)
├── component-id.test.ts  14 cases
├── component-fields.ts   ⭐ F2c: 逆引き index + 選択時 lazy register
├── component-fields.test.ts 11 cases
├── shortcut.ts           internal: Ctrl+Shift+E handler
├── provider.tsx          <EditorHostProvider> + useEditorHost()
├── hooks.ts              public hooks (useEditorMode / Selectable 等)
├── target.ts             ⭐ Target interface + 6 factory
├── target.test.ts        8 cases
├── control.ts            ⭐ Control types + 6 factory
├── control.test.ts       5 cases
├── binder.ts             ⭐ bind() conductor
├── link.ts               ⭐ Editor Link wire (Surface ⇄ Hub / Controller ⇄ Hub)
├── ws-link.ts            WebSocket auto-reconnect transport
├── theme-info.ts         8 theme meta + SWATCH_ROWS
└── layer.tsx             <EditorLayer> headless 2px selection/hover outline overlay
```

## Roadmap

- ✅ Step 1-4: core state / handlers / UI / README
- ✅ Step 5: Target × Control 分離 + `bind()`
- ⏳ Step 6: `editor-host-v0.1.0` publish + apps/site を consumer に rewrite
- 📋 M4: MCP server (`editor_mode_*` stdio tool)
- 📋 M5: Swift runtime (SwiftUI + NSAppearance)
- 📋 M6: Custom Control plugin (oklch-sliders / gradient / spline)

## License

Apache-2.0 — [LICENSE](https://github.com/chronista-club/creo-ui/blob/main/LICENSE)

## Headless EditorLayer と外部 `creo-inspector` 連携

アプリの root に `<EditorHostProvider>` と `<EditorLayer />` を一組配置し、各画面では `bind()` で調整項目を登録します。
`<EditorLayer />` は Web 画面内に調整パネルを描画せず、選択・ホバー・同種部品（sibling）の **2px 青枠オーバーレイのみ** を非侵襲で描画します。調整 UI（グループ一覧・変更差分・リセット・Agent Review 送信）はすべて `Editor Link`（`ws://127.0.0.1:32000/link`）で繋がる外部ネイティブ窓 **`creo-inspector`** が担います。

外部 Inspector（または `useEditorPicking()`）から「画面から選ぶ（`pick`）」を有効にした間だけクリックを選択として捕捉し、1 つ選ぶと通常操作へ戻ります。Escape は選択操作のキャンセル、選択解除、Editor 終了の順です。

下流互換のため `EditorLayerProps`（`appName` / `sections`）および `EditorSection` 型を引き続き公開しています。遠隔 `{ t: 'reset', id? }` は `readonly-text` を除く対象 field を `field.initial` へ戻します（Undo 履歴ではありません）。`selectionRoot` は選べる DOM 範囲を制限し、CSS の書き込み範囲は変更しません。
