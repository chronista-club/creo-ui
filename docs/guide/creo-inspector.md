# Guide: Editor Mode & `creo-inspector`（埋め込み `InspectorPane`・KDL Deck・`CreoRack`・物理機材）

`creo-ui-inspector` は、Web（`@chronista-club/creo-ui-editor-host`）および GPUI（`creo-ui-gpui`）アプリの視覚パラメータを **画面を邪魔せずライブ調整し、追い込んだ差分を AI Agent へ構造化 Review 送信する** ためのネイティブ Inspector 基盤です。

- **埋め込み共通ペイン（`InspectorPane`）**: Vantage Point の R-Peek 等へタイトルバー無し・0 Idle CPU で直接マウントする主流形態です。
- **単体ウィンドウ（`InspectorView` / `creo-inspector`）**: `InspectorPane` を薄いタイトルバー付きウィンドウで包んだスタンドアロン起動形態です。

設計正本は [`docs/design/05-creo-inspector.md`](../design/05-creo-inspector.md) および [`docs/design/04-gpui-native-layer.md`](../design/04-gpui-native-layer.md) を参照してください。

---

## 1. 全体構造（3 層分離）

1. **Layer 1 — App View（パラメータ仕様と Pick 青枠の SSOT）**
   - **GPUI アプリ**: ルート要素に `CreoInspectableExt::controls(node_id, label, &[ControlDef], window, cx)` を 1 行差し込み、`CreoControlReaderExt::control(&SPEC)` で型安全に現在値を読みます。任意で `CreoEditorHost::set_deck(kdl, luau, cx)` によりアプリ同梱 Deck を配信できます。
   - **Web アプリ（Solid 2）**: `@chronista-club/creo-ui-editor-host` の `installLink(host, { deck })` で `ws://127.0.0.1:32000/link`（`vp-daemon` 未起動時は自動で単体 `creo-inspector` の `ws://127.0.0.1:32010/link`）へ接続します（DEV モードの `apps/site` 等は `/_creo/link` 経由で自動接続されます）。コンポーネントノブは `--_<comp>__<knob>` 規約で自動収集されます。
2. **Layer 2 — KDL × Luau Deck 層（8 スロット編成と 1→多マクロ配線）**
   - **3 段階解決優先順（無停止ホットリロード）**:
     1. ローカル上書き: `~/.config/creo/decks/<app>.kdl`（＋任意 `<app>.luau`）— 保存すると即座に反映され、構文エラー時は直前の正常 Deck を維持してエラーを表示します。
     2. App 同梱 Deck: `SurfaceOutbound::Deck` / `InspectorPane::set_bundled_deck(...)`（各 256 KiB 上限）を使用します。
     3. 自動構成（`AutoDerived`）: 未定義アプリも `.controls()` からそのまま動作します。Rack 内 `[⚙]` → **`KDL を書き出す`** で 1 クリック雛形生成（Eject）ができます。
   - **8 スロット境界パディング & 無制限ページ (`page ... lcd="..." accent="..."`)**: KDL の各 `page` は 8 スロット（`BANK_SIZE = 8`）境界に自動整列され、UI 表示用 `label` と実機 ROTO 12 文字 ASCII 用 `lcd`・状態色 `accent` を分離して 5〜32+ ページまで無制限に定義できます。
   - **サンドボックス Luau**: `apply(control_id, val, app)` で 1 つの仮想マクロノブから複数の実 App フィールドを駆動可能です。Review 差分は常に実 App フィールドの変更差分から算出されます。
3. **Layer 3 — `InspectorPane` & 物理機材（LNX 経由）**
   - **最上部 ROOT 固定**: `CreoRack`（`InspectRack`: `ROTO-CONTROL` ⇄ `AKAI LPD8`）が `InspectorPane` の `up_stack` 最上部に固定され、タブ切替やスクロールでも流れません。
   - **1U Faceplate 統合コントロール**:
     - **`[● Live / ○ Idle]`（One-Tap Live Sync & LNX 双方向パッチベイ追従）**: ON で `EditorMode::On`＋未起動の `GearBridge` を全経路自動起動（`hardware_toggle_handler(true)`）し、`ROTO` 優先・次点 `LPD8` の自動 Lease と Rack 自動展開を行います。他アプリ占有時は 1 クリックの **`[引き継ぐ]`** 導線を表示します。OFF で Lease を即時解放して `1U` 折畳みへ戻ります。逆に外部 LNX（`lnx` CLI/MCP や `LnxCreare`）側から Inspect 専用機材の Lease を付与・解除された際にも、`[● Live]` と Rack の展開／折畳みが自動で ON/OFF に追従します。
     - **`[⚙]`（モノクロ Phosphor 設定トグル）**: Rack 筐体内にインライン設定パネルを展開します（VP Hub / LNX ステータス、1 ライナー LNX `CreoSelect::dropdown`、Deck 構成表示 & **`[KDL を書き出す]`**）。独立 `Inspector テーマ` 切替は廃止され、常にホスト Window の `CreoTheme` へ追従します。
     - **`< B1/4 >` & `^`（1U 折畳み）**: バンク移動および 1U 折畳みを行います。0-surface 待機時も `1U` Rack + `[⚙]` が常駐します。
   - **GUI 2-Card 構成（`RotoKnobDeck` + `RotoPadStrip`）**:
     - **UPPER (`RotoKnobDeck`)**: `1U` Faceplate（`[● Live]`・`[⚙]`・`1U` 折畳み）＋ コンテナ幅に応じた可変グリッド（`InspectRackColumns::Auto`: `4×2` / `2×4` / `1×8`）で上部 LCD とロータリーノブ 8 基を表示します。
     - **LOWER (`RotoPadStrip`)**: **常に横並び 1 行（状態色 LED バー ＋ ページタブ × 8 ＋ `◀/▶` バンク送り）** を表示します。Wide（`1×8`）時は UPPER 8 列の真下に縦列が揃い、狭幅 R-Peek でもタブ一覧を一目で切り替えられます（長押し / ダブルタップで該当ページ一括リセット、直下のスリムバー右端に `[🎨 Theme]`・`[◎ Pick]`・`[🔍 Search]` を配置）。

---

## 2. ホストアプリへの埋め込み方（`InspectorPane`）

```rust
use creo_ui_inspector::{
    InspectorPane, InspectorPaneConfig, ReviewTargetCandidate,
};

let config = InspectorPaneConfig {
    initial_focus_surface: None,
    default_review_lane: Some("agent@vantage-point".into()),
    show_embedded_header: false, // false で最上部を CreoRack から直接開始
    decks_dir: None,             // None で ~/.config/creo/decks/
};
let mut pane = InspectorPane::new(hub, config, window, cx);

// 1. アプリ同梱 KDL (+ 任意 Luau) Deck を登録
pane.set_bundled_deck("vp-app", VP_APP_DECK_KDL, Some(VP_APP_DECK_LUAU.into()), cx);

// 2. Opt-in 物理機材 (LNX GearBridge) の起動・停止ハンドラを接続
//    [● Live] ON 時に GearBridge 未起動なら自動で cb(true) が 1 回発火する
pane.set_hardware_toggle_handler(move |enabled, _window, cx| {
    // GearBridge を起動して pane.attach_gear_bridge(gear, cx) / detach_gear_bridge(cx)
});

// 3. Review Dock の 2 層グループ送信先候補を注入（空なら従来の default_review_lane 互換）
pane.set_review_targets(
    vec![ReviewTargetCandidate {
        group: "Vantage Point".into(),
        short_label: "agy@smT".into(),
        detail: Some("UI 調整セッション".into()),
        wire_address: "agent@vantage-point".into(),
        focused: true,
        running: true,
    }],
    cx,
);
```

---

## 3. 単体ウィンドウ起動 & macOS アプリ (`Creo Inspector.app`)

### macOS アプリとしてランチャー（Spotlight / Alfred / Raycast）から起動する

```bash
# ビルド・ad-hoc 署名して /Applications/Creo Inspector.app にインストール
mise run inspector:install

# バンドル生成のみ（packages/inspector/target/macos/Creo Inspector.app）
mise run inspector:app

# 単体配布用アーカイブ生成（packages/inspector/target/macos/CreoInspector-macos-arm64.zip）
mise run inspector:zip
```

- `/Applications/Creo Inspector.app`（Bundle ID: `tech.anycreative.creo-inspector`）として配置・LaunchServices 登録されるため、Spotlight / Alfred / Raycast から **`Creo Inspector`** で即座に呼び出せます（既に起動中の場合は `singleton.rs` の IPC により重複ウィンドウを開かず既存ウィンドウを前面化します）。
- **`creo-ui` ライブラリ出荷との独立性**: `Creo Inspector.app` の更新・配布は npm / crates.io 向けの `release-tag.yml` とは切り離された独立トラックとして運用します。

### CLI から直接起動する

```bash
cd packages/inspector
cargo run --release
```

- **`vp-daemon` 未起動時（ポート完全分離）**: `:32000` は `vp-daemon` 専用として空けたまま、`creo-inspector` 自身は `ws://127.0.0.1:32010/link`（`[::1]:32010` dual-stack）で単体 Hub を待ち受けます。Web `editor-host` および GPUI `CreoEditorHost` は `:32000 → :32010` の順で自動接続し、後から `vp-daemon` が起動すると 3 秒以内に `:32010` を閉じて `VP Hub :32000` へ自動合流します。
- **`vp-daemon` 起動中**: `ws://127.0.0.1:32000/link` の VP `LinkHub` に Controller Peer として自動相乗りし、`wire` 送信が有効になります（ポート変更: `--port <port>` / `CREO_LINK_PORT=<port>`）。

---

## 4. 物理コントローラ対応（LNX 経由）

| 機材 | 優先順位 / モード | 主な連動 |
|---|---|---|
| **ROTO-CONTROL** | Inspect 最優先・`Motorized` | **DAW/MIX モード (`02 0A 07`)** 無停止・Flash 消耗ゼロ投影（既存 MIDI SETUP 消費ゼロ、`MIDI ⇄ MIX` 1 ボタン共存）・無制限 32+ ページ切替（`◀/▶` または Transport `PAGES` / `APPS`）・14-bit モーター＆タッチ追従・12 文字色付き LCD |
| **AKAI LPD8 mk2** | Inspect 次点（ROTO 不在時は自動選択）・`NonMotorized` | Q-Link 8 ノブ（ソフトテイクオーバー Pickup + padding 内角丸 `ValueBar`）・感圧 RGB パッド（Velocity / Aftertouch `0xA0`/`0xD0` + 56-byte RGB SysEx 連続輝度変調） |
| **KORG nanoKONTROL2** | Lane 専用（手動選択可）・`NonMotorized` | 8 ノブ（Pickup 方式）・トランスポートボタンによる Editor Mode / Pick / Bank / Reset / Send 制御 |

- **Luau ドライバ無停止ホットリロード**: `~/.config/creo/midi/{roto,lpd8,nanokontrol2}.luau` に配置・保存すると再起動なしで即時反映されます（構文エラー時は直前の正常 VM を維持します）。

---

## 5. Review 送信と 2 層送信先ピッカー

パラメータを変更するか 1 行メモを入力すると、最下部に **Send Dock** が立ち上がります：

- **送信先ピッカー（`set_review_targets` 注入時）**:
  - トリガーに **`(<Repo名>) <short_label>`**（例: `(Vantage Point) agy@smT`）を表示します。
  - クリックで 2 層スクロールリスト（`max-h: 260px`）を展開し、上部に稼働中セッション（Repo 見出し配下に `● <short_label> <detail>`、`focused` に `現在` 印）、下部に折りたたみ `待機中 (N)` を表示します。
  - **誤爆防止（送信後自動復帰）**: 既定ではホストの `focused == true` セッションへ自動追従します。別セッションを手動選択して送信した場合は、送信完了後に手動上書きを自動クリアして現在フォーカス中のセッションへ復帰します。
- **`wire 送信` / `MD コピー`**: 変更された実フィールドの変数名・初期値・現在値＋1 行メモを構造化 Markdown として対象 Agent へ送信します（同時にクリップボードへも控えをコピーします）。
