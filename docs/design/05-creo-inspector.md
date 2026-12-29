# 05. 単体ネイティブ Inspector (`creo-inspector`) と物理機材・Luau・VP `wire` 統合

> **Status**: Active（実機 ROTO / nanoKONTROL2 連携済み・1-Window 並列プロセスタブ & 図と地 3 層 GUI 稼働中）
> **Related**: `mem_1ChsNosTLfPnoePjUn4KnC`、`mem_1ChwNCrP8fQJnFizoBuLa1`、`mem_1ChwRSaAo1Szjsfk1R6DDB`、`mem_1ChwTz8f1yLyyFAZrRyQug`、[Editor Link](editor-link.md)、[design 03](03-app-editor.md)、[design 04](04-gpui-native-layer.md)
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

    subgraph HubLayer["Editor Link Hub (:32000 VP / :32010 単体分離)"]
        VPHUB["vp-daemon LinkHub (:32000 専用)<br/>(起動中は Controller Peer 相乗り + wire 配送)"]
        EMBHUB["creo-inspector 内蔵 Hub (:32010 専用)<br/>(:32000 は一切 bind せず 3s 周期で VP 合流監視)"]
    end

    subgraph Inspector["creo-inspector (packages/inspector · 1-Window GPUI 0.3)"]
        IPC["SingleWindowGuard (singleton.rs)<br/>(重複起動を IPC ACTIVATE で既存 1 Window へ集約)"]
        UI["InspectorView (CreoEdgeShell + CreoTitlebar)<br/>(並列プロセスタブ · 図/地/裏 3層認知レイヤー)"]
        TABS["SurfaceTabStore (bank.rs)<br/>(タブ別独立 state: scope / bank / pickup / filter / note)"]
        LUAU["LuauScriptHost (mlua 0.12)<br/>(~/.config/creo/midi/*.luau 無停止ホットリロード + LedReconciler)"]
        GEAR["GearBridge (lnx-client / midir)<br/>(2-sided quiescence オンデマンド Lease)"]
        IPC --> UI
        UI <--> TABS
        TABS <--> GEAR
        GEAR <--> LUAU
    end

    subgraph LNX["lnx-server (Signal Hub + Lease Broker)"]
        ROTO["Melbourne Instruments ROTO-CONTROL<br/>(DAW/MIX Mode '02 0A 07' · 無制限 32+ ページ · 14bit Ch16 Motor + 0-Flash 即時投影)"]
        NK2["KORG nanoKONTROL2 / AKAI LPD8<br/>(8ch CC + RGB SysEx / External LED)"]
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

1. **ハイブリッド接続トポロジーとポート完全分離（`hub.rs` — `:32000` VP 専用 × `:32010` 単体 Hub + 自動合流、`mem_1ChzvRXdc5qSWgbw5JhitX` / `mem_1CiN6wLMnKxQidWk7YWDSB`）**:
   - `:32000`（`DEFAULT_LINK_PORT`）は **`vp-daemon`（`LinkHub` + `/api/health`）専用ポート** とし、単体 `creo-inspector` が先行起動しても `:32000` を自ら bind して `vp-daemon` のループバック応答を横取りすることは一切しない。
   - 起動時は先に `ws://[::1]:32000/link` → `ws://127.0.0.1:32000/link` へ `{ t: "hello", v: 1, role: "controller" }` での Peer 接続を試行し、`vp-daemon` が応答した場合は `VP Hub :32000`（`VpControllerPeer`）として合流する。
   - `:32000` が未起動の場合は、単体内蔵 `EmbeddedHub` を **`:32010`（`FALLBACK_LINK_PORT`、IPv4 `127.0.0.1:32010` + IPv6 `[::1]:32010` dual-stack）** で待ち受けつつ、バックグラウンドで 3 秒周期に `:32000` を再プローブする。後から `vp-daemon` が起動した瞬間に `:32010` の単体 Hub を自動停止し、シームレスに `VpControllerPeer { port: 32000 }` へ合流する。
   - Surface 側（Web `@chronista-club/creo-ui-editor-host` の `installLink` / `wsLink` および GPUI `creo-ui-gpui` の `EditorLinkClient`）も既定で `ws://127.0.0.1:32000/link` → `ws://127.0.0.1:32010/link`（`FALLBACK_LINK_URL` / `FALLBACK_EDITOR_LINK_URL`）の順に接続を試行し、`:32000` 未起動時はバックオフ遅延ゼロで即座に `:32010` へフォールバックする（再接続時は再び `:32000` 最優先から試行）。
2. **Virtual Control Machine × ROTO DAW/MIX (`02 0A 07`) 0-Flash 動的投影 × GUI 2-Card 分離（`vcm.rs`, `rack.rs`, `gear_bridge.rs`, `mem_1CiPvesGWoxA8a36wbaYPp` / `mem_1CiPz2LCC9PBpau69t8L7U`）**:
   - **旧 MIDI Mode `SETUP 10`（4 バンク固定＋`ApplyGearSetup` Flash 書込）からの脱却**: Ladyland 等の既存 MIDI SETUP（`01..08+`）を 1 枠も消費せず、本体 Flash 消耗ゼロ・無停止（~50ms）で無制限ページ（`1..=32+` ページ：`Layout / View / Rhythm / Ambient / Lane / ...`）を切り替えるため、LNX 仮想ポート越しに **ROTO DAW/MIX モード（`DAW_START: 02 0A 01` → `hello 02 0A 02` keepalive → `02 0A 04/05/07/08` 8 列色付き LCD バッチ + Ch16 `0xBF` 14-bit CC/ボタン/タッチ）** を直接駆動する（ROTO 本体の `MIDI ⇄ MIX` ボタン 1 発で他アプリの MIDI SETUP と完全共存、`02 0C 01` MIX 復帰時に全列自動再同期）。
   - **Virtual Control Machine (`vcm.rs`)**:
     - **2 ストローク `◀ + ▶` フォーカス (`toggle_strip_focus`) × 1 項目単位ライブ Cursor 移動 (`step_focused_cursor`)**: 実機 ROTO の **`◀ + ▶` 左右キー同時押し（SysEx `02 0C 05` = `CycleLevel`）** で下部 **`RotoPadStrip`（`A`：KDL 複数ページ時は `Pages`、通常時は `Global / Theme / <surface.tree コンポーネントノード群>` の `Scene`）へフォーカスが移動** し、再度の **`◀ + ▶` 同時押しで即座にフォーカス解除（`VcmLevel::Controls` 復帰）** となる。`RotoPadStrip` フォーカス中はカード自体がブランドアクセント枠で点灯（縦レイアウトジャンプ 0px）し、**`◀ / ▶` 単押しで Cursor が 1 項目ずつ左右へ移動**（ページ右端スロット 8 で `▶` を押すと次ページ `2/2` 先頭へ自動送り、左端スロット 1 で `◀` を押すと前ページ末尾へ自動戻し、最終有効項目で停止して空き `·` パッドへは踏み込まない）するとともに、**Cursor 移動に連動して `Center`（パラメータ一覧 / Theme Studio）および画面 `UPPER` ノブ・対象アプリの 2px 選択枠がリアルタイムに切り替わる**。
     - 前後 8 枠の仮想トラック余白（`02 0A 04/05` → `02 0A 06` / `02 0A 14,15`、`can_prev = cursor > 0` / `can_next = cursor + 1 < total`）宣言による MIX 面の物理 `◀ / ▶` 単押し有効化、実機 FW 3.3.0 の離上 `00` 非送信ボタンに合わせた押下エッジ即 `Tap` / `260ms DoubleTap`（`on_hardware_button`）、`02 0A 0A`（TRANSPORT 要求）への `02 0A 0B` 応答、LNX Lease 引継ぎ時の `1.5s` 無音安全弁（`assume_ready`）、4ms SysEx 直列ペーシング、および `RotoHardwareFace`（`FUNC Focus 0C 02` / `TRANSPORT 0A 0A` / `PLUGIN 0B 01` オーバーレイ警告）を単一正本として備え、実機 ROTO と画面 2-Card に同一の `RotoSurfaceSnapshot` を供給する。KDL `page` も `page "lane" label="Lane" lcd="LANE" accent="cyan"` として UI 用 `label` と実機 ASCII 12 字 `lcd` を分離保持できる。
   - **GUI 2-Card 分離 (`RotoKnobDeck` + `RotoPadStrip`)**:
     - **UPPER (`RotoKnobDeck`)**: `1U` `RackFaceplate`（`[● Live]`・`[⚙]`・`1U` 折畳み）＋ コンテナ実測幅に応じた可変グリッド（`InspectRackColumns::Auto`: `<268px` `4×2` / `268..520px` `2×4` / `>=520px` `1×8`）。標準幅 R-Peek（`~328px`）ではノブが大きく回しやすい `2×4`、拡幅した R-Peek（`520..560px`）や下部 Peek では `1×8` へ自動遷移する。
     - **LOWER (`RotoPadStrip`)**: **常に横並び 1 行（状態色 LED バー `Off/Dim/Lit/Alert` ＋ タブラベル × 8 ＋ `◀/▶` バンク送り）**。Wide `1×8` 時は UPPER 8 列の真下に縦列が 1:1 で揃い、狭幅 R-Peek でもページ一覧の視認性を崩さない。
   - **One-Tap Live Sync と協調 Handshake (`AutoGearInterlock` & `GearUiCommand::SetLiveSync` & `SIGTERM` 即時解放)**:
     - **`ROTO` / `LPD8` ＝ Inspect 専用、`nanoKONTROL2` ＝ Lane 専用** に役割を分離し、`InspectorPane` の `Live` ボタン（`set_surface_live_mode` / `GearUiCommand::SetLiveSync`）一発で LNX Lease と `InspectRack` の展開状態を整える。
     - **`Live` ON**: 物理接続中（`present == true`）の Inspect 専用機材（**ROTO-CONTROL** 優先 0、次点 **AKAI LPD8** 優先 1）のうち未占有・待機中機材を自動 Lease して `LINKED` 状態へ移し、`InspectRack` を自動展開して物理モーター・8 ミニ LCD・下部 RGB ボタンを一斉同期する。他アプリ（VP / `ladyland` 等）が Active lease または `expected == true` で占有中の場合は自動強奪せず、ラック直下に 1 クリック Takeover 導線（`find_peer_held_inspect_gear` → `[引き継ぐ]`）を表示する。USB 未接続時はそのまま `VIRTUAL` で画面操作可能。
     - **`Live` OFF**: `creo-inspector` が保持中の Inspect 専用機材の LNX Lease を即時 `SetEnabled(false)` で解放（`ladyland` 等他アプリへ即座に譲れる 0 Idle CPU 状態）し、`InspectRack` を `1U` へ折りたたむ。
     - **外部 LNX パッチベイ双方向追従 (`ExternalLeaseFollow`, `mem_1CiN6wLMnKxQidWk7YWDSB`)**: アプリ（`InspectorPane`）側の `[● Live]` 操作だけでなく、外部 LNX 側（`lnx` CLI/MCP や `LnxCreare`、他アプリの Takeover `Event::Quiesce`）から Inspect 専用機材（`ROTO` / `LPD8`）の Lease を付与・解除された際にも、`InspectorPane` の `[● Live]`（接続中 Surface の `EditorMode`、未接続待機時は Standby Live）と `InspectRack` の展開／`1U` 折畳みがフィードバックループ無しで自動 ON/OFF 追従する（`⚙` パネル内の明示 `[解除]` クリック時のみ Virtual Rack 操作のため Live を維持）。
     - ウィンドウ終了時および親プロセスからの `SIGTERM` / `SIGINT` 受信時も安全に `SetEnabled(false)` + `client.close()` を完遂する。
3. **nanoKONTROL2 等はサンドボックス化 Luau + Pickup + `LedReconciler`（`luau.rs`）**:
   - `mlua 0.12`（`sandbox(true)`、メモリ上限 `4 MiB`、1 呼び出し `100,000` interrupt 回数上限、入力テーブル `readonly`）。
   - `~/.config/creo/midi/<gear>.luau` →（`roto` 以外の固定 CC 機材のみ `~/.config/vp/midi/<gear>.luau`）→ 同梱 `builtin/{roto,nanokontrol2}.luau` の順で解決し、ファイルの `(mtime, len)` 変化で無停止ホットリロードする（構文エラー時は直前の正常 VM を維持し UI にエラーピルを表示）。
   - 非モーターノブの値飛びを防ぐため、`PICKUP_EPS = 1.5 / 127.0` または現在値またぎまで値を動かさない Pickup 状態機械を通す。
4. **Linux Headless CI と macOS ネイティブ実行の feature 分離（`Cargo.toml`）**:
   - `default = ["desktop", "midi-io"]` で macOS ネイティブ GUI + CoreMIDI + LNX が動く一方、Ubuntu CI では `cargo test --lib --no-default-features` により ALSA / X11 システムヘッダ不要で `protocol`・`bank`・`luau`・`hub`（実 TCP WebSocket 往復）・`singleton`・`ui` を全件自動検証できる。
5. **1-Window 並列プロセスタブ集約とタブ別独立 `SurfaceTabState`（`singleton.rs`, `bank.rs`, `main.rs`）**:
   - 外部の複数ターゲットプロセス（VP・各 Web DEV アプリ・単体 GPUI アプリ）は並列稼働したまま、`creo-inspector` ウィンドウは LinkHub ポート単位で **1 Window に集約**する。
   - 2 つ目以降のプロセスが `creo-inspector [--port <port>] [--surface <surface_id>]` を spawn した際は、`$TMPDIR/ci-<user>/w-<port>.sock`（`0700` 専用ディレクトリ内・macOS/BSD `SUN_LEN=104` 上限安全長の Unix ドメインソケット、非 Unix はループバック TCP 制御ポート）経由で既存ウィンドウへ `CREO_INSPECTOR_ACTIVATE\t<surface_id>` を送り、既存ウィンドウを前面化＋該当プロセスタブへフォーカスさせた上で即座に `exit(0)` する（クラッシュ残留ソケットは接続不能検知で自動回収）。
   - 各接続プロセス（Surface）は統合 34px `CreoTitlebar` 内の並列タブとして並び、`SurfaceTabStore`（`SurfaceTabCoreState` + `SurfaceUiHandles`）により **タブごとに独立した状態**（`全体 / 部品` スコープ、`bank_index`、`pickup[8]`、`modified_only` フィルタ、検索クエリ、折りたたみグループ、送信先 VP Lane、1 行メモ `CreoInput`、スクロール位置）を保持する。単一アプリの `#0` サフィックスは隠し、同一 `app` 名が複数接続されたときのみ `App · #0` / `#1` で識別する。
   - **横長 `808 × 520` 基準ウィンドウと起動時マルチディスプレイ復元（`window_state.rs`, `main.rs`, `ui.rs`）**: 単体 `creo-inspector` の初回基準サイズを `1×8` 横一列 `RotoKnobDeck` ＋ 8 スロット `RotoPadStrip` が 1:1 で縦整列する **`808 × 520`**（最小サイズ `380 × 440`）とし、移動・リサイズ・ディスプレイ移動のたびに `~/.config/creo/inspector-window.json`（`$CREO_INSPECTOR_WINDOW_STATE_PATH` / `$XDG_CONFIG_HOME/creo/inspector-window.json` 対応）へ `display_uuid`（`PlatformDisplay::uuid()`）とウィンドウ矩形をデバウンス＋終了時アトミック保存する。次回起動時は前回のスクリーンと位置・サイズを復元し、メニューバー・Dock・画面端からのはみ出しは `visible_bounds` 内へ安全にクランプ、外部ディスプレイ切断時はサイズを維持したままプライマリ画面中央へ自動リポジションする（`320 × 118` の Mini Float HUD 遷移中・表示中は通常ウィンドウ矩形を上書きしない）。
6. **「図・地・裏」3 層認知レイヤー GUI（`ui.rs`, `CreoSlider::compact_strip`）**:
   - **図（Figure — 今触っている対象・初期値からの変更差分・異常通知）**:
     - アクティブなプロセスタブ、および **初期値から変更されたパラメーター（`modified == true`）** のみが左 2px ブランドアクセント線・ブランド色連続スライダーバー・初期値基準点（origin tick）・ブランド色数値・`↺` リセットボタンで前景に浮かび上がる。
     - `変更・送信 (N)` を独立タブに隔離せず、`change_count >= 1`（または送信直後ステータス表示中）のときだけ `CreoEdgeShell::down_edge` から **下部 Send Dock**（`● N 件の変更`・`[変更のみ絞込]`・送信先 Lane・1 行メモ `CreoInput`・`[wire 送信]` / コピー）が立ち上がる。Hub 切断・Luau エラーのピルも異常時のみ現れる。
   - **地（Ground — 静かな調整卓の器・未変更パラメーター）**:
     - カード in カードの多重枠線と `[-]` / `[+]` ボタン箱を撤去し、64 セグメント隙間ゼロの連続 6px ピルバー `CreoSlider::compact_strip(true)` でグループ見出し付きのフラット行として整列させることで、**1 ハードウェアバンク＝8 パラメーターが `760px` ウィンドウ 1 画面内にスクロールなしで収まる**密度を確保する。
     - 物理 MIDI 機材を lease していない間は `1..8` ノブ番号バッジ自体を非表示にし、Hub 正常接続時も緑ピルを常時主張させない。
     - **Rack 最上部 ROOT 固定の 1 枚岩レイアウト (`mem_1Ci8Tax2ByrSrUe5JfqWuP`)**:
       1. **最上部固定 ROOT (`CreoRack` / `InspectRack`)**: `ROTO-CONTROL` / `AKAI LPD8`（`resolve_auto_inspect_rack_variant` により LPD8 のみ接続環境でも自動 `LPD8` フェイス）がスクロール領域の外側最上部に常駐し、フェイスプレートに `[⇄ LPD8/ROTO]`・`<B1/N>`・`[● Live / ○ Standby]`・`[⚙]`・`^`（1U 折畳み）を統合する。`show_embedded_header = false`（VP R-Peek 埋め込み等）時は前座バーゼロで即座に Rack から始まる。
       2. **カテゴリタブ ＋ 右アクション帯 (`30px`)**: Rack 直下に `Global | Theme | 各コンポーネント...` の横スクロール並列タブと右端 `[◎ Pick]` `[🔍 検索]` を 1 行に収める。
   - **裏（Latent — Rack 内 `⚙` 設定パネル）**:
     - 独立した前座設定ドロワー（旧 `render_latent_drawer`）および独立 `Inspector テーマ` 切替は廃止（Window の `CreoTheme` へそのまま追従）。
     - Rack ヘッダの `⚙` を開いた時だけ Rack 内側に VP Hub / LNX 状態・1 ライナー `CreoSelect::dropdown`（`[● LNX] [使用中/選択中コントローラ ▾] [接続/解除]`）・`Deck 構成 (KDL × Luau)` ＋ `[KDL を書き出す]` を展開する。
7. **埋め込み共通 `InspectorPane` と Target ピッカー拡張口・Motorized 自動適応・5 基本動作契約（`ui.rs`, `bank.rs`, `mem_1Ci5qip7DjFcXFq2uomTGr`）**:
   - **タイトルバー無しの埋め込み本体 `InspectorPane` と薄い単体ラッパー `InspectorView` の分離**: 単体 `creo-inspector` と VP R-Peek Inspector の二重実装を解消するため、`InspectorPane` を 0 Idle CPU（`watch::changed().await` + `poll_fn` 完全イベント駆動）・オプトイン `GearBridge`（`attach_gear_bridge` / `detach_gear_bridge`）・Window 単位テーマ解決（Theme Studio Live Preview も自ウィンドウのみ適用・解除時復元）として公開。単体 `InspectorView` は `InspectorPane` を内包し `CreoTitlebar` / Always-on-Top / Mini Float HUD / IPC 前面化だけを担う。
   - **VP Target ピッカー拡張口 (`ExternalTargetCandidate` / `ExternalLaneBinder`)**: 接続済み `/link` Surface に加え、ホスト（VP）から稼働中 lane の Local URLs 等を未接続候補として注入できる。候補クリック時にホスト側コールバック（ブラウザ起動等）を発火し、対応する `lane_wire_address` を新規接続された Surface の Review 送信先 lane へ自動紐付けする。
   - **Motorized 有無自動適応 & 5 基本動作契約 (`MotorMode`, `InspectorVerb`, `InspectorAction`)**: `BankController::apply_control_input` が `MotorMode::Motorized`（ROTO / X-Touch: 即時追従＋Touch 調停）と `MotorMode::NonMotorized`（nanoKONTROL2 / LPD8: 連続 `Knob`/`Fader` へ非同期 echo 保護付き Soft-Takeover Pickup 自動挿入、`Toggle`/`Trigger` 立ち上がりラッチは即時反応）を実ハードウェア入力経路と `InspectorPane::dispatch_action` で一本化し、`Target / Mode / PickScope / BankControls / ResetCommit` の 5 動詞契約へ統一する。
8. **KDL 卓モデリング × サンドボックス Luau 紐付け（`deck.rs`, `mem_1Ci5ujLH9DS5B1FLSvhXzf`）**:
   - **3 層責務分離**: Layer 1（App View `.controls()` / Web CSS＝生パラメータ仕様・`min..max`・`Pick` 青枠の SSOT）、Layer 2（Deck 層 `<app>.kdl` + 任意 `<app>.luau`＝8 スロット Page 編成・12 文字 LCD 名・LED 色・1→多マクロ配線）、Layer 3（Gear Driver `~/.config/creo/midi/*.luau` + `lnx`＝CC14・モーター・LED プロトコル）。
   - **3 段階 Deck 解決優先順と無停止ホットリロード**:
     1. **ローカル上書き (`~/.config/creo/decks/<stem>.kdl` ＋任意 `<stem>.luau`)**: `mtime` 変化で再ビルドなしに UI と ROTO 32 席へ即時ホットリロード（構文エラー時は直前の正常 Deck を維持しつつエラーバナーを表示、削除時は下位層へ自動復帰）。
     2. **App 同梱 Deck (`SurfaceOutbound::Deck` / `InspectorPane::set_bundled_deck`)**: アプリ側が同梱した KDL（＋任意 Luau、各 `256 KiB` 上限。超過時は拒否して直前の有効 Deck を保持しつつ `DeckSourceInfo.error` / `last_error` にエラー通知）を接続時に自動適用。
     3. **自動構成 (`AutoDerived`)**: 未定義アプリは `.controls()` からそのまま動作し、Rack 内設定パネルの **`KDL を書き出す` (Eject)** ボタン 1 クリックで `~/.config/creo/decks/<stem>.kdl` を生成して編集を始められる。
   - **8 スロット境界ページ整列と Review 差分の正本維持**: KDL の各 `page` は 8 スロット（`BANK_SIZE = 8`）境界へ自動パディングされるため、Page 1（例: 5 ノブ）の空き席に Page 2 の項目が混ざらず ROTO の Page 1..4 と 1:1 に一致する。また Luau `apply(control_id, val, app)`（`kdl.deck(DECK_KDL)` による `readonly` テーブル注入・4 MiB メモリ上限・100,000 interrupt 回数上限・単一 C 呼び出しバックトラックを防ぐ `string.find/match/gmatch/gsub/rep` 無効化サンドボックス）で仮想マクロノブから複数の実 App フィールドを駆動した場合も、Review 差分（`collect_review_changes`）は常に実 App フィールドの変更差分を出力する。
9. **1 ライナー LNX セレクト & `CreoRack`（`InspectRack`: `ROTO` ⇄ `LPD8`）仮想・実機双方向ラック（`ui.rs`, `bank.rs`, `builtin/lpd8.luau`, `mem_1Ci6sZzM7RkmacKCTiUMgM`）**:
   - `build_lnx_gear_select_model` により、複数接続された物理機材（`ROTO-CONTROL` / `LPD8 mk2` / `nanoKONTROL2` / `X-TOUCH` / `maru` 等）を `使用中 → 接続待機/他アプリ → 未接続（disabled）` 順に整列した **1 ライナー `CreoSelect::dropdown`** へ集約し、狭幅 R-Peek（`~328px`）での複数段折り返しをゼロにする。
   - `build_inspect_rack_slots_with_touch` が現在の 8 スロットバンクと連続パッド圧力（`pad_touch` / `pad_touch_active`）・連続 min/max 上端値バー連動（`value_bar_linked`）・明確なボタン動作ラベル（`RESET` / `ON` / `OFF` / `TRIG` / `NEXT`）を `InspectRack` へ同型投影し、物理ノブ／ボタン操作パルス（1.2s）およびスロット／コントロール行ホバーによる双方向因果ハイライトとともに `InspectorPane` にマウントする。
   - 同梱 `builtin/lpd8.luau`（Q-Link `CC 70..77` / `CC 1..8` → `set_editor_knob`、RGB パッド `NoteOn/NoteOff 36..43` ＋ `PolyAftertouch (0xA0)` / 2-byte `Aftertouch (0xD0)` → `set_editor_slot_touch` ＆ `press_editor_slot_button`、56-byte フル RGB パッド LED SysEx `F0 47 7F 4C 06 00 30 ... F7` による `25%..100%` 連続感圧輝度変調）を追加し、LNX 接続時はモーター・LED・感圧パッドが双方向同期、未接続時も画面上のマウス上下ドラッグ＆クリックで仮想コントローラとして即座に調整できる（`mem_1Ci71XBszkapFcQQoVs8Ah`）。

## やってはいけない

- **物理 CoreMIDI ポートを `lnx-server` を飛ばして直接開く**: 他アプリ（VP / Ladyland）との混線・ゴースト点灯の原因になる。必ず `lnx_client::Client` で lease した `Lnx/creo-inspector/...` 仮想ポートのみを開き、`Event::Quiesce` と終了時の `SetEnabled(false)` を守る。
- **ROTO の連続値変更（スライダー操作・ノブ回転）ごとに `ApplyGearSetup` を呼ぶ**: Serial 書き込み中は `configuring=true` で MIDI が一時停止するため、`ApplyGearSetup` はタブ／選択部品の席レイアウトが変わったときだけ（デバウンス＋同一内容スキップ付きで）呼び、値追従は必ず 14-bit MIDI CC（`RotoMidiSync`）で行う。
- **非ループバック接続や `Origin: null` を内蔵 Hub で通す**: Cross-Site WebSocket Hijacking 防止のため `admit_loopback_origin` の検査を外さない。
- **App View（`.controls()`）と Deck KDL でパラメータの上下限や Review 正本を二重管理して壊す**: 1:1 `bind="<field_id>"` 項目は App 側の型・`min..max`・`initial` を自動継承し、Review 送信は常に `raw_surface` の実フィールド差分から算出する（仮想マクロ ID を App への Review 差分に混ぜない）。

## Status log

- 2026-12-10: `mem_1ChsNosTLfPnoePjUn4KnC`（PR 3）として `packages/inspector`（`creo-inspector`）を新設。ハイブリッド `LinkHub`・8 ノブバンク & Pickup・ROTO `RotoProfile` 投影・`mlua` Luau 無停止ホットリロード・VP `wire` / Markdown Review 送信を実装。
- 2026-12-12: `mem_1ChwNCrP8fQJnFizoBuLa1` として、`creo-inspector` を **1-Window 並列プロセスタブ（`singleton.rs` IPC 集約 + `--surface` フォーカス + タブ別独立 `SurfaceTabStore`）** と **「図・地・裏」3 層認知レイヤー GUI**（`CreoEdgeShell` + `CreoTitlebar` 統合・`CreoSlider::compact_strip` による 1 バンク 8 項目 1 画面収容・未接続 LNX 機材の折りたたみ退避・変更発生時のみ立ち上がる下部 Send Dock）へ刷新。
- 2026-12-12: `mem_1ChwRSaAo1Szjsfk1R6DDB` として、接続中の ROTO / nanoKONTROL2 を `creo-inspector` 起動・前面化時に自動 LNX Takeover 連動する `AutoGearInterlock`（他アプリの `Event::Quiesce` 協調譲渡・手動 OFF 尊重・初回 `ApplyGearSetup` デバウンス最適化）および `SIGTERM` / `SIGINT` 時の QUIC セッション即時解放ハンドラを実装。
- 2026-12-12: `mem_1ChwTz8f1yLyyFAZrRyQug` / `mem_1ChwU1L9qyogckqqqbd2K4` として、共通キー規約 **「ROTO トラック LCD 文字列 ＝ Inspector Edit UI の地（Ground）表示」**、ROTO 14-bit ノブ分解能（`ControlMode::Cc14`, `0..=16383` = 16,384 分割 + サブピクセル連続 `CreoSlider::compact_strip`）、および macOS CoreMIDI メインスレッドアンカー＋仮想ポート増分自動接続を実装。
- 2026-12-13: `mem_1ChxgAswh5tTQ8zVuX1srj` として、`creo-ui-gpui` に `#![forbid(unsafe_code)]` な `set_window_always_on_top` / `supports_window_always_on_top`（macOS `NSFloatingWindowLevel` / `NSNormalWindowLevel`）を追加し、`creo-inspector` タイトルバー右端に地（Ground）側のピン留めトグル（`PushPin` / `PushPinFill`）を実装。
- 2026-12-13: `mem_1Chy3SaFCzn9yogPKBjQtJ` として、コンテキストバーの無ラベル Editor Mode スイッチを廃止し、タイトルバー右クラスタへクリック起動兼用の Creo Inspector ステータス UI（`● Live` / `○ Standby`）を統合。コンテキストバーは件数付き `全体 N | 部品 N` ＋ `Pick` ＋ バンク ＋ 検索へ純化。
- 2026-12-13: `mem_1ChyEgCwUCn8ZY561wwTh9` として、「全体 / 部品」の二分割タブを廃止して **`Global` と各コンポーネントがそれぞれ 1 タブで並ぶ並列タブ行** へ刷新し、直下に地（Ground）側の 1 行 Breadcrumb バー（`App › Global` / `App › 親 › 選択中部品`）＋ `一覧へ戻る` / `選び直す` を追加。`SurfaceTabCoreState::visible_fields` / `knob_fields` の一本化と `was_picking` エッジ同期により、同じ部品の再 Pick を含め一切戻れなくなる不具合を解消。
- 2026-12-13: `mem_1ChyLUPDiQPRSoYn9Vxeth` として、横 1/3 幅（`380〜450px`）基準で Titlebar からヘッダー全体を再設計。Titlebar を `[● App ▾]` ＋ 2 アイコン（`[🎛]` `[📌]`）へダイエットし、2 段目に `Live/Standby` ＋ Breadcrumb ＋ ツール行、3 段目に横フル幅 1 行スクロールの並列タブ帯を配置して折り返しによる縦膨張をゼロ化。
- 2026-12-13: `mem_1ChyPY2s4zczERR4rXCijH` として、`AutoGearInterlock` が他クライアント（VP 等）の Active lease / `expected == true` 機材を起動・フォーカス時に自動 `takeover: true` で強奪しないよう修正（未割当・自分所有待機・完全遊休機材のみ自動取得し、意図的切替は Latent ドロワーの手動クリックのみ `takeover: true` を維持）。
- 2026-12-17: `mem_1Ci5qip7DjFcXFq2uomTGr` / `mem_1Ci5ujLH9DS5B1FLSvhXzf`（Route B Step 1 + KDL×Luau Deck）として、タイトルバー無し・0 Idle CPU・オプトイン `GearBridge`・Window 単位テーマ対応（`on_release` 自動復元付き）・`ExternalTargetCandidate` Target ピッカー拡張口を備えた埋め込み共通 `InspectorPane` を抽出し、単体 `InspectorView` を薄いラッパーへ整理。あわせて `packages/inspector/src/deck.rs` を新設し、KDL 卓モデリング（8 スロット境界 `page`・12 文字 LCD・LED 色・1クリック Eject）× サンドボックス Luau 紐付け（`kdl.deck(DECK_KDL)` + `apply` マクロ展開、ローカル `~/.config/creo/decks/` ＞ App 同梱 ＞ `.controls()` 自動構成の 3 段階ホットリロード）、`MotorMode` 実経路一本化、`Trigger` 立ち上がりラッチ、および `InspectorVerb` / `InspectorAction` 5 基本動作契約を実装。
- 2026-12-17: `mem_1Ci6sRf7Vx9ZK1wmCiFmwk` / `mem_1Ci6sZzM7RkmacKCTiUMgM` / `mem_1Ci71XBszkapFcQQoVs8Ah` として、Latent ドロワーの物理コントローラ一覧を 1 ライナー `CreoSelect::dropdown`（`build_lnx_gear_select_model`）へ集約し、`InspectorPane` に `CreoRack` / `InspectRack`（`ROTO Rack` カプセル ⇄ `LPD8 Rack` 感圧 Touch パッド＆外付け液晶 HUD、`1U Faceplate` 折畳み・仮想/LNX 双方向連動）および `builtin/lpd8.luau`（Velocity / Aftertouch 感圧連携＋AKAI LPD8 mk2 56-byte フル RGB パッド SysEx 対応）を統合。
- 2026-12-18: `mem_1Ci8PciYBURabrAN5Tgudp` / `mem_1Ci8PsRyS9TnaH1JspsTb7` として、`InspectorPane` / `GearBridge` に One-Tap Live Sync（`Live` ON で `ROTO` 優先・次点 `LPD8` 自動 Lease＆`InspectRack` 自動展開・他アプリ占有時 1 クリック Takeover 導線、`Live` OFF で即時解放＆1U 折畳み）、ROTO 上端連続値バー連動、ボタン動作ラベル（`RESET`/`ON`/`OFF`/`TRIG`/`NEXT`）、および物理／画面スロット⇄コントロール行の双方向因果ハイライトを実装。
- 2026-12-18: `mem_1Ci8Tax2ByrSrUe5JfqWuP` として、`InspectorPane` の `Live` より上の前座パネルおよび独立 `Inspector テーマ` 切替を廃止し、`CreoRack`（`ROTO-CONTROL` / `AKAI LPD8`）を最上部 ROOT 固定へ移設して `[● Live]` と `[⚙]`（LNX / VP Hub / Deck 構成 KDL×Luau 書き出し）を Rack 自身へ統合。Rack 直下にカテゴリタブ＋`[◎][🔍]` を配置し、`resolve_auto_inspect_rack_variant` により LPD8 のみ接続環境（mitomac 等）でも完全に同等の最上部固定 `LPD8 Rack` 体験を担保。複数ページ KDL Deck（`ProjectedSurface::global_pages`）がある場合は下部タブバーへ各 Deck ページを 1:1 表示（末尾 `Theme`）し、タブクリック ⇄ 画面 Rack `< B1/4 >` ⇄ 物理 ROTO 4 バンク / 32 席操作が双方向 1:1:1 連動するように統合。
- 2026-12-18: `mem_1Ci8ceySBRJGSw9iVxKs8A` として、`ReviewTargetCandidate` / `InspectorPane::set_review_targets` を追加し、Review Dock の送信先ピッカーを `(<group>) <short_label>` 表記＋稼働中 Repo グループ／折りたたみ待機中（`待機中 (N)`）の 2 層スクロールピッカーへ刷新。既定はホストの `focused == true` セッションへ自動追従し、別セッションへ手動送信した場合は送信完了後に手動上書きを自動クリアして現在フォーカス中セッションへ復帰する（誤爆防止・`targets` 空時は従来の `default_review_lane` 互換を維持）。あわせて複数ページ KDL Deck 時は下部テキストタブを厳密に **1 タブ = 1 バンク**（Deck ページのみ）とし、`Theme` を右端 `[◎ Pick]` `[🔍 Search]` の隣の単色 Phosphor パレットアイコン（`CreoIconName::Palette`）へ移設。
- 2026-12-18: `lnx-client` / `lnx-gear` を `f81ad29b`（`SelectGearPage` RPC 対応）へ更新し、下部 Deck タブクリック・`< B1/4 >`・`StepEditorBank` から `GearUiCommand::SelectRotoPage { page }` → `client.select_gear_page` で物理 ROTO-CONTROL の Page 1〜4 を自動切替するように統合（`RotoPageSync` により `SetRotoKnob` 追従時のループ送信抑止・同一ページ重複抑止・新規 lease / setup 完了後の現在ページ揃え込みを保証）。
- 2026-12-26: `mem_1ChzvRXdc5qSWgbw5JhitX` / `mem_1CiN6wLMnKxQidWk7YWDSB` として、`:32000` を `vp daemon` 専用に完全分離し、単体 `creo-inspector` の内蔵 `EmbeddedHub` を `:32010`（`FALLBACK_LINK_PORT`）専用化＋3 秒周期の `:32000` 自動合流へ刷新（Web `@chronista-club/creo-ui-editor-host` の `installLink` / `wsLink` と GPUI `creo-ui-gpui` の `EditorLinkClient` も `:32000 → :32010` ゼロ遅延自動フォールバックに対応）。あわせて `ExternalLeaseFollow` を実装し、外部 LNX（`lnx` CLI/MCP・`LnxCreare`・他アプリ `Quiesce`）からの Inspect 機材 Lease 付与・解除に対して `[● Live]` と `InspectRack` 展開／`1U` 折畳みが双方向に自動追従するように統合。
- 2026-12-26: `mem_1CiPvesGWoxA8a36wbaYPp` / `mem_1CiPxN4xEvia3fh9oijSZt` / `mem_1CiPynmu8UM5Tt1V8K589D` / `mem_1CiPz2LCC9PBpau69t8L7U` として、`packages/inspector/src/vcm.rs`（`VirtualControlMachine` 3 階層 `Apps → Pages 32+ → Controls`・`PadGestureTracker` `Tap/DoubleTap/Hold`・`RotoSurfaceSnapshot`・純粋 `RotoMixProjector`）、KDL `page` の `lcd` / `accent` 属性、GUI 2-Card 分離（`packages/gpui/src/rack.rs`: 幅応変グリッド `InspectRackColumns::Auto` 対応 UPPER `RotoKnobDeck` ＋ 常時 1 行 8 スロットタブバー LOWER `RotoPadStrip`）、および `gear_bridge.rs` の ROTO DAW/MIX（`02 0A 01` → `02 0A 04/05/07/08` + Ch16 14-bit CC/ボタン/タッチ、Flash 書込ゼロ・MIDI SETUP 消費ゼロ）動的投影を実装。
- 2026-12-26: `mem_1CiPzNAHSgxuj762QD1mgw` / `mem_1CiQ7eksKhF9jeZD66GDqE` として、リポジトリ公式ブランドアイコン（`assets/brand/icon.svg` → Apple HIG 余白付きマルチ解像度 `icon.icns`）を用いた macOS アプリバンドル **`Creo Inspector.app`**（`tech.anycreative.creo-inspector`, `NSPrincipalClass = GPUIApplication`）のビルド・ad-hoc 署名・`/Applications` インストールスクリプト `scripts/bundle-inspector-macos.ts`（`mise run inspector:app` / `mise run inspector:install` / `mise run inspector:zip`）を整備。`creo-ui` ライブラリ群の出荷（`release-tag.yml`）とは完全に分離した独立アプリ配布トラックとし、Spotlight / Alfred / Raycast 起動時の最小 `PATH` 環境でも Theme Studio の `bun run build` が動作するよう補強。
- 2026-12-28: `mem_1CiTxedeDJrgZN3zN1fnDD` として、`ladyland` 実機 FW 3.3.0 検証で確立した DAW/MIX 仕様を `creo-inspector`（`vcm.rs` / `gear_bridge.rs` / `ui.rs`）へバックポート。`◀ + ▶` 同時押し（`02 0C 05`）による MIX 面のままでの `Scene Tree`（`VcmLevel::Scene`）階層巡回、仮想余白宣言（`02 0A 04/05/06`）による MIX 面物理 `◀ / ▶` 単押し有効化、FW 3.3.0 離上 `00` 非送信ボタンの押下エッジ即 `Tap / DoubleTap`、`02 0A 0A → 02 0A 0B` 応答、Lease 引継ぎ時 `1.5s` `assume_ready` 安全弁、4ms SysEx ペーシング、および `RotoHardwareFace` 案内表示を統合。
- 2026-12-29: `mem_1CiVTTh9sikmChUAdbJX1m` として、単体 `creo-inspector` の基準ウィンドウサイズを `1×8` 横長 **`808 × 520`**（最小 `380 × 440`）へ刷新し、`packages/inspector/src/window_state.rs` によるマルチディスプレイ位置・サイズ永続化（`~/.config/creo/inspector-window.json`、`display_uuid` 照合・`visible_bounds` はみ出しクランプ・外部モニタ切断時のプライマリ中央リポジション・Mini Float HUD 矩形保護）を実装。あわせて `◀ + ▶` 同時押し（`02 0C 05`）を下部 `RotoPadStrip` フォーカス ⇄ 解除の 2 ストロークトグル（`toggle_strip_focus`）へ純化し、フォーカス中の `◀ / ▶` 単押しで 1 項目ずつ Cursor 移動（端でのページ自動送り）＋ `Center` リアルタイム切替（`step_focused_strip_cursor`）を統合。
