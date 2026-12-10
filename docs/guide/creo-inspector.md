# Guide: `creo-inspector` の起動と物理機材（ROTO / nanoKONTROL2）・Luau カスタマイズ

`creo-inspector` は `creo-ui-gpui` で構築された単体ネイティブ Editor Mode Inspector アプリです。ブラウザ・WebView 内の画面を邪魔せず、すべてのアプリの視覚トークンとコンポーネントノブ（`--_<comp>__<knob>`）を一つの外部ウィンドウと机の物理機材（ROTO-CONTROL / KORG nanoKONTROL2）から調整し、追い込んだ差分を AI Agent へ送れます。

## 1. 起動方法

```bash
cd packages/inspector
cargo run --release
```

- **`vp-daemon` 未起動時**: `creo-inspector` 自身が `ws://127.0.0.1:32000/link` を待ち受けます。
- **`vp-daemon` 起動中**: `ws://127.0.0.1:32000/link` の VP `LinkHub` に Controller Peer として自動相乗りし、VP 上の稼働中 Lane 一覧と `wire` 送信ボタンが有効になります（ポート変更時は `--port 32010` または `CREO_LINK_PORT=32010`）。

## 2. 対象アプリ（Surface）の繋ぎ方と要素ピック

- DEV モードの `apps/site`（`bun run --cwd apps/site dev`、Safari HTTPS でも `/_creo/link` proxy 経由で自動接続）や Vantage Point を開くと、Inspector 上部の Surface セレクタに自動表示されます。
- **`画面から選ぶ`** を押して対象アプリ上の部品をクリックすると、対象アプリ側には **2px の青い選択枠** だけが表示され、Inspector の **「部品」** タブにそのコンポーネントの調整ノブが並びます。

## 3. ROTO-CONTROL / KORG nanoKONTROL2 の接続（LNX 経由）

`Lnx Create.app`（`lnx-server`）が常駐している環境では、Inspector 上部に検出された機材ボタン（`ROTO-CONTROL` / `nanoKONTROL2` 等）が並びます。

- ボタンをクリックすると LNX 上で `creo-inspector` が lease を取得し（再度クリック、または Inspector 終了で元のアプリへ自動返却）、即座に連動が始まります：
  - **ROTO-CONTROL**: 現在のバンク 8 項目がモーターノブに自動回転同期し、13 文字ラベルと `select` 項目の物理ロータリー段数クリック（選択肢名表示つき）が投影されます（`◄` / `►` でバンク移動）。
  - **KORG nanoKONTROL2**（ビルトイン `nanokontrol2.luau`）:
    - `CYCLE` (CC 46): Editor Mode ON / OFF
    - `SET` (CC 60): 「画面から選ぶ (Pick)」ON / OFF
    - `MARKER ◀ / ▶` (CC 61 / 62): タブ移動（`全体` → `部品` → `変更・送信`）
    - `◀◀ / ▶▶` (CC 43 / 44): ノブ 1〜8 のバンク移動
    - `RECORD` (CC 45): 変更差分 ＋ メモを Agent（VP `wire` / クリップボード）へ送信
    - `STOP` (CC 42): 全項目を既定値へリセット
    - `TRACK ◀ / ▶` (CC 58 / 59): 接続中 Surface の切り替え
    - ノブ 1〜8 (CC 16..23): 番号バッジ `1`〜`8` の項目を調整（現在値と重なった瞬間にバッジがブランド色に点灯して追従する Pickup 方式）

## 4. Luau スクリプトの無停止ホットリロード

`~/.config/creo/midi/nanokontrol2.luau`（無ければ `~/.config/vp/midi/nanokontrol2.luau` も参照）にスクリプトを置いて保存すると、Inspector を再起動せずに即座にボタン割り当てや LED 点灯条件を更新できます（文法エラー時は直前の正常スクリプトが維持され、ヘッダにエラー行番号が表示されます）。

## 5. 追い込んだ差分を Agent へ送る

**「変更・送信」** タブを開き、1 行メモ（例: *「Card の余白をこのバランスでトークンに反映して」*）を入力して **`VP wire へ送信`**（単体起動時は **`Markdown をコピー`**）を押すと、`--_<comp>__<knob>` 変数名・既定値・変更後の値が構造化された状態で対象 Lane の AI Agent へ届きます。
