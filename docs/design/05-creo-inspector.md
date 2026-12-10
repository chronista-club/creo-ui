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
        ROTO["Melbourne Instruments ROTO-CONTROL<br/>(DAW SysEx RotoProfile · 14bit Motor · Steps)"]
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
2. **ROTO-CONTROL は DAW SysEx 経路（`RotoProfile`）を使用（`bank.rs`, `gear_bridge.rs`）**:
   - USB Serial の `ApplyGearSetup` は Flash 書き込み中に MIDI が停止するため動的選択追従には使わない。
   - `lnx_gear::gear_profile::roto::RotoProfile`（`DAW_START` + 1 秒 `ping()` + `learn_parameter` + `knob_position` Ch16 14bit CC）を用い、`number` は連続モーター追従（双極は `center_detent`）、`select`（2〜16 択）は物理 N 段ロータリースイッチ＋選択肢名液晶表示、`boolean` は 2 段（`OFF` / `ON`）へ即時投影する。静電容量 `KnobTouch` 押下中はモーター逆駆動を抑止する（「手が主」）。
3. **nanoKONTROL2 等はサンドボックス化 Luau + Pickup + `LedReconciler`（`luau.rs`）**:
   - `mlua 0.12`（`sandbox(true)`、メモリ上限 `4 MiB`、1 呼び出し `100,000` 命令上限、入力テーブル `readonly`）。
   - `~/.config/creo/midi/<gear>.luau` → `~/.config/vp/midi/<gear>.luau` → 同梱 `builtin/nanokontrol2.luau` の順で解決し、ファイルの `(mtime, len)` 変化で無停止ホットリロードする（構文エラー時は直前の正常 VM を維持し UI にエラーピルを表示）。
   - 非モーターノブの値飛びを防ぐため、`PICKUP_EPS = 1.5 / 127.0` または現在値またぎまで値を動かさない Pickup 状態機械を通す。
4. **Linux Headless CI と macOS ネイティブ実行の feature 分離（`Cargo.toml`）**:
   - `default = ["desktop", "midi-io"]` で macOS ネイティブ GUI + CoreMIDI + LNX が動く一方、Ubuntu CI では `cargo test --lib --no-default-features` により ALSA / X11 システムヘッダ不要で `protocol`・`bank`・`luau`・`hub`（実 TCP WebSocket 往復）を全件自動検証できる。

## やってはいけない

- **物理 CoreMIDI ポートを `lnx-server` を飛ばして直接開く**: 他アプリ（VP / Ladyland）との混線・ゴースト点灯の原因になる。必ず `lnx_client::Client` で lease した `Lnx/creo-inspector/...` 仮想ポートのみを開き、`Event::Quiesce` と終了時の `SetEnabled(false)` を守る。
- **ROTO の動的 `selection` 切替ごとに `ApplyGearSetup`（USB Serial Flash 書換）を呼ぶ**: Flash 摩耗と数百 ms〜数秒の MIDI 停止を招くため、動的投影は必ず `RotoProfile::learn_parameter` を使う。
- **非ループバック接続や `Origin: null` を内蔵 Hub で通す**: Cross-Site WebSocket Hijacking 防止のため `admit_loopback_origin` の検査を外さない。

## Status log

- 2026-12-10: `mem_1ChsNosTLfPnoePjUn4KnC`（PR 3）として `packages/inspector`（`creo-inspector`）を新設。ハイブリッド `LinkHub`・8 ノブバンク & Pickup・ROTO `RotoProfile` 投影・`mlua` Luau 無停止ホットリロード・VP `wire` / Markdown Review 送信を実装。
