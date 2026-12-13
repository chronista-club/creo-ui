# 03. アプリ共通 Editor

> **Status**: Active（2026-12-10 よりパネル UI は外部 `creo-inspector` へ移管、Web 側は Headless 選択枠に純化）
> **Related**: `mem_1CfhYLwFUNkDpFgDaxw1z4`、`mem_1ChsNosTLfPnoePjUn4KnC`、[Editor Mode](editor-mode.md)、[Editor Link](editor-link.md)
> **対象**: `packages/editor-host/src/{layer,provider,selection,shortcut,link}.ts`（`layer` / `provider` は `.tsx`）、`apps/site/src/App.tsx`

## 目的

アプリに一つの Provider と EditorLayer を置き、編集対象と反映範囲を読み取れる調整卓にする。
旧 Discovery / Global / Surface の並びでは、consumer が登録した tool 項目が DOM 選択に
紐付かない限り見つからなかった。アプリ全体・画面の各部・変更した項目を共通の入口にする。
本設計は editor-mode.md の旧 panel 情報構造と常時クリック選択を置き換える。

## 構成と契約

- `layer.tsx`: Headless な選択・ホバー・同種部品（sibling）の 2px 青枠オーバーレイのみを描画（Web 内フローティングパネルは撤去し、外部 GPUI ネイティブアプリ `creo-inspector` に統一）。下流互換のため `EditorLayerProps` / `EditorSection` 型契約は維持する。
- `provider.tsx`: アプリの Host・picking state・DOM 部品解決器を所有し、`config.link` 有効時に `Editor Link` 経由で外部 Inspector / Hub と同期する。
- `selection.ts`: picking 中だけクリックを捕捉し、一つ選んだら picking を終了。
- `shortcut.ts`: Escape は picking 解除 → 選択解除 → Editor 終了。

Editor を開いても通常のクリックは止めない。「画面から選ぶ」の間だけ選択として扱う。
明示 bind の選択も従来の CSS component 発見も同じ入口を使う。component class の変更は
アプリ内の同種 component すべてへ作用し、その範囲をパネルに表示する。
selectionRoot は選べる範囲であって CSS の書き込み先ではない。

`EditorLayer` には下流互換のため `appName` と `sections`（`EditorLayerProps` / `EditorSection`）を任意指定できるが、Web 画面内でのパネル描画は行わない。項目の一覧・グループ分類（文字・色・余白・各 group）・変更差分の表示とリセットは、すべて `Editor Link` 先の外部 `creo-inspector`（および Hub）が担う。

変更した項目は登録中 field の `initial` と現在値の差分である（旧 `class override` は外部 Inspector への統一に伴い廃止）。field の `reset`（`Editor Link` の `{ t: 'reset', id? }`）は `host.setValue(id, initial)` を通し、`readonly-text` は変更・リセット対象に含めない。既存の永続値も差分に含む。これは操作履歴の Undo ではなく、登録定義の既定値への復帰である。解除済み field の履歴管理は行わない。

## consumer の移行

```tsx
<EditorHostProvider>
  <App />
  <EditorLayer
    appName="Vantage Point"
    sections={[
      { id: 'sidebar', label: 'Sidebar', fieldIds: ['sidebar.size'],
        scopeLabel: 'Sidebar のすべての repo 名' },
    ]}
  />
</EditorHostProvider>
```

fieldIds は実際の bind の Target ID に合わせる。props 無しでも既存の登録を表示できる。
アプリの root に一組を配置し、route / lane / pane ごとに Provider を増やさない。
このライブラリはプロセス全体の singleton を強制せず、別アプリの独立 Host は維持する。
VP の依存更新と appName / sections の指定は consumer 側の作業。

## 検証

`tests/components/app-editor.test.tsx` で Web 内パネル非描画（Headless 2px 選択枠のみ）、通常クリック保護と遠隔 `pick` 捕捉、Escape の段階解除、遠隔 `reset`（`readonly-text` 保護）および `select_node` 切替後の座標追従を確認する。既存 runtime suite、型・lint、package build と tarball 導入検査を維持する。

## やってはいけない

- scopeLabel を DOM root の制限と読み替え、global CSS の影響を局所と表示しない。
- 変更一覧を「全操作の履歴」と呼ばない。
- R03 登録所有権・R05 Target 同期・R07 DOM scope の未完改善を完了扱いしない。

## Status log

- 2026-10-05: Chrome desktop / mobile で操作と表示を確認。旧 site の34ページに残った Provider / Layer 二重化を解消。runtime 406件・component 18件、35 exports の fresh / locked install を検証。
- 2026-10-05: アプリ共通パネル、明示 picking、差分確認を追加。R03 の WIP テストは別ブランチに保持。

- 2026-10-05: PR #173 / #174 を通して main に統合。editor-host-v0.9.0（6aa36a2）として release cut。
- 2026-12-10: アスリート体型化（`mem_1Chs28dbjhtgV3epSSz7FN` Step 3）で旧 4-region 時代の死蔵 `ExportBar` / `ThemeEditor` / `commitToTokens` と未使用 `editor-mode` トークンを撤去し、公開 barrel export を整理。
- 2026-12-10: 外部ネイティブ Inspector 統一裁定（`mem_1ChsNosTLfPnoePjUn4KnC`「案２だね。残しても使わない。に決めちゃおう」）により、Web 画面内のパネル描画コード（`app-panel.tsx` / `fields.tsx` / `class-overrides.ts`）を撤去し、`<EditorLayer />` を 2px 選択・ホバー枠のみの極薄レイヤーへ純化。
