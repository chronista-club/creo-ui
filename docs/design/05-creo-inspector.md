# 05. 単体ネイティブ Inspector (`creo-inspector`) と物理機材・Luau・VP `wire` 統合

> **Status**: Active（実機 ROTO / nanoKONTROL2 連携は実機確認待ち）
> **Related**: `mem_1ChsNosTLfPnoePjUn4KnC`、[Editor Link](editor-link.md)、[design 03](03-app-editor.md)、[design 04](04-gpui-native-layer.md)
> **対象**: `packages/inspector/**`

## Abstract

これまで各 Web アプリの WebKit / ブラウザ内部に描画していた `<EditorLayer />` 調整パネルを撤去し、**`creo-ui-gpui` 製の単体ネイティブ外部ウィンドウアプリ `creo-inspector`（`packages/inspector`）へ調整卓を完全統一**する。対象アプリ（Chrome / Safari / Wry WebView / SwiftUI / GPUI）は `Editor Link`（`ws://127.0.0.1:32000/link`）で宣言データと 2px 選択枠だけを担い、物理機材（**ROTO-CONTROL** と **KORG nanoKONTROL2**、サンドボックス化 **Luau** 無停止ホットリロード）および **「追い込んだ変更差分 ＋ 1 行メモ → VP `wire` 送信」** を一つの外部調整ループに統合する。

## Architecture

```mermaid
flowchart LR
    subgraph Surfaces["対象アプリ（Headless Surface + 2px 青枠）"]
        WEB["Chrome / Safari DEV<br/>(@chronista-club/creo-ui-editor-host)"]
        WRY["Wry WebView<br/>(VP / GFP)"]
    end

    subgraph HubLayer["Editor Link Hub (:32000/link)"]
        VPHUB["vp-daemon LinkHub<br/>(起動中は Controller Peer 相乗り + wire 配送)"]
        EMBHUB["creo-inspector 内蔵 Hub<br/>(単体起動時は自ら :32000 を listen)"]
    end

    subgraph Inspector["creo-inspector (packages/inspector · GPUI 0.3)"]
        UI["InspectorView<br/>(creo-ui-gpui 12 部品 · 8 Theme)"]
        BANK["BankController<br/>(8 個バンク · Pickup · ROTO ParamSpec / Touch 調停)"]
        LUAU["LuauScriptHost (mlua 0.12)<br/>(~/.config/creo/midi/*.luau 無停止ホットリロード + LedReconciler)"]
        GEAR["GearBridge (lnx-client / midir)<br/>(2-sided quiescence オンデマンド Lease)"]
        UI <--> BANK
        BANK <--> GEAR
        GEAR <--> LUAU
    end

    subgraph LNX["lnx-server (Signal Hub + Lease Broker)"]
        ROTO["Melbourne Instruments ROTO-CONTROL<br/>(MIDI Mode SETUP 10 'CREO' · 32席 · 7bit Motor + roto.luau)"]
        NK2["KORG nanoKONTROL2<br/>(8ch CC + External LED)"]
    end

    WEB == "ws://127.0.0.1:32000/link" ==> VPHUB
    WRY == "ws://127.0.0.1:32000/link" ==> VPHUB
    WEB -. "単体時" .-> EMBHUB
    VPHUB <== "role: controller / review -> wire" ==> UI
    EMBHUB <==> UI
    GEAR <== "Unison QUIC + Lnx/creo-inspector/*" ==> LNX
    LNX <==> ROTO
    LNX <==> NK2
```

### 主要な設計判断

1. **ハイブリッド接続トポロジー（`hub.rs` — Peer-First Dual-Stack 探索）**:
   - macOS（BSD ソケット）では `vp-daemon` が IPv6 `*:32000`（`[::]:32000`）を LISTEN 中でも別プロセスの IPv4 `127.0.0.1:32000` bind が `AddrInUse` にならず通ってしまうため、起動時は **先に `ws://[::1]:32000/link` → `ws://127.0.0.1:32000/link` へ `{ t: "hello", v: 1, role: "controller" }` での Peer 接続を試行**する。
   - `vp-daemon`（`v0.104.0+`）が応答した場合は `VP Hub :32000` として合流し、VP `LinkHub` 上の全 Surface と稼働中 Lane 一覧（`lanes` / `activeLane`）を購読する。
   - `:32000` に誰も LISTEN していない場合のみ、`creo-inspector` 自身が内蔵 `EmbeddedHub`（IPv4 `127.0.0.1:32000` + IPv6 `[::1]:32000` dual-stack）を bind して単体完結する。非対応プロセスが `:32000` を占有中の場合は `:32010` でフォールバック待機しつつ 3 秒周期で再試行する。
2. **ROTO-CONTROL は「MIDI モード `SETUP 10 ("CREO")`（内部 index `9`）＋ `roto.luau`」の 2 層ハイブリッド（`bank.rs`, `gear_bridge.rs`, `builtin/roto.luau`）**:
   - Ladyland（`SETUP 01–04` = `0..3`）・VP（`SETUP 09` = `8`）と同じ LNX の流儀に揃え、`SetGearSetups([9])` で空き枠 `SETUP 10 ("CREO")` を確保する（lease 解放時は `lnx-server` が元のアプリの Setup へ自動復帰）。
   - **ハードウェア配線・液晶・モーター層（Rust）**: 1 Setup 内の全 32 ノブ席（4 ページ × 8 ノブ、Channel 15 `CC 0..31`）と 8 アクションスイッチ（全 4 ページ共通、Channel 15 `CC 64..71`）をデバウンス差分 `ApplyGearSetup` で同期する。日本語ラベル項目は `field.id` / `css_var` 末尾から 12 文字以内の印字可能 ASCII 名（例: `"本文"` → `"text.body"`）を自動導出し、`select` / `boolean` は段付きロータリークリック（`Steps`）、双極 `number` は `CentreIndent` を付与する。値の変更中は Serial 書き込みを一切行わず、7-bit CC モーター追従 `RotoMidiSync`（手回し受信から `0.3s` の逆駆動抑止ホールドつき）のみで滑らかに追従する。
   - **操作マッピング・LED 層（Luau）**: 同梱 `builtin/roto.luau`（`~/.config/creo/midi/roto.luau` で無停止ホットリロード上書き可）が `CC 0..31` → `act:set_roto_knob(seat, val)`（ページ `2..4` 操作時は UI バンクも自動追従）および下部 8 ボタン（`< BANK` / `BANK >` / `TAB` / `PICK` / `EDITOR` / `SURFACE` / `RESET` / `SEND WIRE`）と `LedReconciler` 差分 LED 点灯を担う。
3. **nanoKONTROL2 等はサンドボックス化 Luau + Pickup + `LedReconciler`（`luau.rs`）**:
   - `mlua 0.12`（`sandbox(true)`、メモリ上限 `4 MiB`、1 呼び出し `100,000` 命令上限、入力テーブル `readonly`）。
   - `~/.config/creo/midi/<gear>.luau` →（`roto` 以外の固定 CC 機材のみ `~/.config/vp/midi/<gear>.luau`）→ 同梱 `builtin/{roto,nanokontrol2}.luau` の順で解決し、ファイルの `(mtime, len)` 変化で無停止ホットリロードする（構文エラー時は直前の正常 VM を維持し UI にエラーピルを表示）。
   - 非モーターノブの値飛びを防ぐため、`PICKUP_EPS = 1.5 / 127.0` または現在値またぎまで値を動かさない Pickup 状態機械を通す。
4. **Linux Headless CI と macOS ネイティブ実行の feature 分離（`Cargo.toml`）**:
   - `default = ["desktop", "midi-io"]` で macOS ネイティブ GUI + CoreMIDI + LNX が動く一方、Ubuntu CI では `cargo test --lib --no-default-features` により ALSA / X11 システムヘッダ不要で `protocol`・`bank`・`luau`・`hub`（実 TCP WebSocket 往復）を全件自動検証できる。

## やってはいけない

- **物理 CoreMIDI ポートを `lnx-server` を飛ばして直接開く**: 他アプリ（VP / Ladyland）との混線・ゴースト点灯の原因になる。必ず `lnx_client::Client` で lease した `Lnx/creo-inspector/...` 仮想ポートのみを開き、`Event::Quiesce` と終了時の `SetEnabled(false)` を守る。
- **ROTO の連続値変更（スライダー操作・ノブ回転）ごとに `ApplyGearSetup` を呼ぶ**: Serial 書き込み中は `configuring=true` で MIDI が一時停止するため、`ApplyGearSetup` はタブ／選択部品の席レイアウトが変わったときだけ（デバウンス＋同一内容スキップ付きで）呼び、値追従は必ず 7-bit MIDI CC（`RotoMidiSync`）で行う。
- **非ループバック接続や `Origin: null` を内蔵 Hub で通す**: Cross-Site WebSocket Hijacking 防止のため `admit_loopback_origin` の検査を外さない。

## Status log

- 2026-12-10: `mem_1ChsNosTLfPnoePjUn4KnC`（PR 3）として `packages/inspector`（`creo-inspector`）を新設。ハイブリッド `LinkHub`・8 ノブバンク & Pickup・ROTO `RotoProfile` 投影・`mlua` Luau 無停止ホットリロード・VP `wire` / Markdown Review 送信を実装。
