# Editor Link — editor-host を外の相手と繋ぐ（D-16）

> **Status**: Active
> **Related**: [Editor Mode](editor-mode.md) D-10 / D-16、[design 03](03-app-editor.md)、[design 04](04-gpui-native-layer.md)、creo-memories thread `editor-link`（`mem_1CgX1jeiGkJJWUaxQHMRhz`）、外部ネイティブ Inspector 統合（`mem_1ChsNosTLfPnoePjUn4KnC`）
> **対象**: `packages/editor-host/src/{link,ws-link,layer,provider}.ts`（`layer` / `provider` は `.tsx`）、`packages/gpui/src/editor_host.rs`、`apps/site/{vite.config.ts,src/App.tsx}`

## 目的

Editor Mode が持っているもの — `fields` / `selection` / `values` / `mode` / `picking` / `tree` — をそのままの形で外の相手（単体ネイティブ `creo-inspector` や VP `LinkHub`）へ流し、相手からの `set` / `mode` / `pick` / `reset` / `select_node` を受け取る口です。相手がそれを何に写すか（外部 GPUI 調整卓、机の ROTO / Korg nanoKONTROL2、AI Agent の `wire`）は `editor-host` では決めません。**`editor-host` は MIDI を知らない**まま、Headless なデータ通信と 2px の選択・ホバー枠（`<EditorLayer />`）だけに徹します。

## 契約（wire）

JSON の text message、1 message = 1 object、`t` で種別を表します。この節が wire の SSOT です。

### 1. 面（Surface）⇄ Hub（`ws://127.0.0.1:32000/link`）

#### 面 → Hub（`LinkOutbound`）

| `t` | payload | いつ |
|---|---|---|
| `hello` | `v`（wire 版、今は `1`）、`app`（名札）、`surface`（面の id） | open 直後 |
| `mode` | `mode: 'on' \| 'off'` | open 直後、変わった時 |
| `picking` | `active: boolean` | open 直後（picking bridge 有効時）、picking 状態が変わった時 |
| `fields` | `fields: LinkField[]`（**全量**、差分ではない） | open 直後、`register` / `unregister` で一覧が変わった時 |
| `selection` | `selection: { targetId, fieldIds, componentId? } \| null` | open 直後、変わった時（OFF による clear も含む） |
| `values` | `values: Record<id, value>` | open 直後、`get` への返答 |
| `set` | `id`、`value` | 面の側で値が変わった時（console / reset 等） |
| `tree` | `nodes: LinkTreeNode[]` | open 直後（tree bridge 有効時）、`mode: 'on'` 遷移時、`select_node` 適用後 |
| `deck` | `kdl: string`、`luau?: string` | open 直後（App 同梱 Deck 設定時）、Deck 更新時（`protocol.rs` 側では `MAX_DECK_PAYLOAD_BYTES` = 256 KiB 上限） |

`LinkField` は `EditorField` の宣言部分（`id / label / type / semantic / scope / group / order / role / persistence / constraints / initial / cssVar / short / accent / controlShape / centerDetent`）で、`apply` などの関数は乗りません。`type` には `'number' | 'color' | 'string' | 'boolean' | 'select' | 'readonly-text' | 'trigger'` が指定できます。`short`（省略可・`1..=12` printable ASCII、例 `"A1 UNFOLD"`, `"P3 BRIGHT"`）と `accent`（省略可・`#RRGGBB` グループ色）、`controlShape`（省略可・`'knob' | 'fader' | 'toggle' | 'trigger'`）、`centerDetent`（省略可・`boolean`、バイポーラ中央デテント有無）は、外部 Inspector の「地（Ground）」レイヤー表示および物理機材（ROTO-CONTROL トラック LCD / 83色パレット / 物理形状投影）と 1:1 で共有される後方互換キーヒントです（`editor-host` 自身は MIDI を知らないまま宣言キーとして透過運搬します）。`selection` と `tree` からも DOM 要素参照や `DOMRect` は落とします。

#### Hub → 面（`LinkInbound`）

| `t` | payload | 面の振る舞い |
|---|---|---|
| `set` | `id`、`value` | 知っている field なら `host.setValue`（echo 抑止）。知らない id は黙って捨てる |
| `mode` | `mode` | `enable()` / `disable()`（echo 抑止） |
| `get` | — | `mode → [picking] → fields → selection → values → [tree] → [deck]` を送り返す（`hello` は含まない） |
| `pick` | `active: boolean` | 「画面から選ぶ」を遠隔で ON / OFF する（`active: true` 時に `mode === 'off'` なら自動で `enable()` し、`mode` と `picking` を返す） |
| `reset` | `id?: string` | 指定 `id`（省略時は変更済み全 field）を `initial` に戻し、変化した分を `set` で通知する（`readonly-text` / `trigger` は対象外） |
| `select_node` | `id: string` | 部品ツリーの該当ノードを選択・スクロールして 2px 枠を出し、`selection`（および lazy 登録された `fields` と最新 `tree`）を返す |
| `theme_vars` | `vars: Record<string, string>` | ライブ ThemeDesigner 用の `--color-*` custom property を `themeTarget`（既定 `document.documentElement.style`）へ適用し、今回含まれない前回の適用キーを解除する（Web `link.ts` / Inspector `protocol.rs`） |
| `clear_theme` | — | `theme_vars` で適用した `--color-*` custom property の上書きをすべて解除する（Web `link.ts` / Inspector `protocol.rs`） |

### 2. Controller（`creo-inspector`）⇄ Hub（`ws://127.0.0.1:32000/link`）

`vp-daemon` 未起動時は `creo-inspector` 自身が `:32000/link` の Hub として待ち受け、`vp-daemon` 起動中（`:32000` bind 済み）は `creo-inspector` が `role: 'controller'` の peer として VP `LinkHub` に相乗りします。

- **Controller → Hub（`LinkControllerInbound`）**:
  - `{ t: 'hello', v: 1, role: 'controller', app: 'Creo Inspector', controller: string }`
  - `{ t: 'get' }` — `hub_state` の再送要求
  - `{ t: 'focus', surface: string }` — 操作対象 Surface の明示フォーカス切替
  - `{ t: 'surface_cmd', surface: string, cmd: LinkInbound }` — 指定 Surface への `set`（Hub 側で数値変換・clamp）/ `mode` / `pick` / `reset` / `select_node` / `get` 転送
  - `{ t: 'review', surface, app, targetLane?, note, selection?, changes }` — 追い込んだ変更差分＋1 行メモを VP `wire` 経由で対象 Lane の Agent へ配送依頼
- **Hub → Controller（`LinkControllerOutbound`）**:
  - `{ t: 'hub_state', hub, activeSurface, surfaces: LinkSurfaceSnapshot[], lanes?, activeLane? }`
    - `LinkSurfaceSnapshot`（Rust `protocol.rs` では `SurfaceSnapshot`）は `{ surface, app, mode, picking, fields, selection, values, tree, deck?, deckError? }` を保持します。`deck` は `{ kdl: string, luau?: string }`（`LinkDeckPayload`）、`deckError`（Rust `SurfaceSnapshot::deck_error`）はサイズ上限超過など `deck` 適用エラー時の診断メッセージです。
  - `{ t: 'surface_event', surface, event: LinkOutbound }`
  - `{ t: 'review_ack', ok, deliveredTo?, messageId?, error? }`

### 規則とブラウザ制約の回避

- **echo 抑止**: 相手から届いた `set` / `mode` そのものは相手へ返しません。副作用の `selection: null` や、`pick` / `reset` / `select_node` で変化した状態だけを返します。
- **Safari / `WKWebView` の HTTPS Mixed Content 回避**: Safari は `https://` ページから平文 `ws://127.0.0.1:32000` を弾くため、HTTPS Vite 開発サーバ（`apps/site` 等）では同一オリジン `/_creo/link` を `ws://127.0.0.1:32000/link` へ WS proxy して `wss://<host>/_creo/link` 経由で接続します。Wry アプリでは `window.ipc` を `LinkTransport` に差す経路も選べます。
- **GPUI ネイティブ Surface 実装**: 純 Rust / GPUI 0.3 アプリ（`Vantage Point` GPUI 版等）は `creo_ui_gpui::CreoEditorHost`（`packages/gpui/src/editor_host.rs`）を利用します。ループバック限定 URL 検証、macOS dual-stack（`[::1]` → `127.0.0.1`）接続、および `async-channel` によるゼロ遅延 `cx.spawn` 更新を内蔵し、Web 版 `installLink` と同一の `LinkOutbound` / `LinkInbound` wire 契約を話します。`apply_editor_outline` により `<EditorLayer />` と同等の 2px 選択枠を描画できます。

## やってはいけない

- Link に MIDI の語彙（knob / fader / pad / ControlEvent / ParamSpec）を足す。写すのは外部 Inspector / Hub 側の仕事です。
- Web 画面側の `<EditorLayer />` にインライン調整パネルを再実装する（mako 裁定 2026-12-10 `mem_1ChsNosTLfPnoePjUn4KnC`：調整 UI は外部 `creo-inspector` に一本化）。
- host 側で値を clamp / 変換する。
- 公開本番 site で `link` を有効にする。
- `fields` を差分で送る。全量が契約です。

## Status log

- 2026-10-30: 起草と実装（PR #178）。VP daemon を hub にする / URL 固定 / token 当面なし。
- 2026-12-10: `creo-inspector` 外部ネイティブ窓への一本化（`mem_1ChsNosTLfPnoePjUn4KnC`）に伴い、Surface wire に `picking` / `pick` / `reset` / `tree` / `select_node` と Controller ⇄ Hub wire 契約を追加。`apps/site` の旧 `creo-agent-bridge` を撤去し Safari HTTPS 対応の Vite `/_creo/link` WS proxy に統合。
- 2026-12-10: GPUI ネイティブ Surface 向け `creo_ui_gpui::CreoEditorHost`（`packages/gpui/src/editor_host.rs`）を追加。
- 2026-12-12: 共通キー規約（`mem_1ChwTz8f1yLyyFAZrRyQug` / `mem_1ChwU1L9qyogckqqqbd2K4`）として、`LinkField` / `EditorField` / `EditorFieldSpec` に後方互換の optional フィールド `short`（`<= 12` printable ASCII）と `accent`（`#RRGGBB`）を追加。
