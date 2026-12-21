# Creo Character (`@chronista-club/creo-character`)

Status: Active — 2026-12-22
Memory: Action `mem_1CiEy6aLxXKK1Jf7whGQH1` / Release `mem_1CiF5dNtgTe5bVs2Hc8LKr` / 3-repo contract `mem_1CiExojnWA9R9RJ65vCAfL` / Spec `mem_1CfcsxDHYBxDWyiWbseZ3j` / Design `mem_1CfcthaSiHjWhjr8JCBZ5f`
Related: [`docs/design/rhythm.md`](./rhythm.md), [`docs/guide/00-agent-entry.md`](../guide/00-agent-entry.md)

## 1. Overview (Why & Scope)

`packages/character` (`@chronista-club/creo-character`) は、`modeling-factory` が出力する `CharacterType` カタログ（`character-catalog.v1.json`）と `chronista-hub` が永続化・配信する `CreoPersona` v1 レシピを受け取り、Web 上のどこでも同じ性格・造形・振る舞いのキャラクターを再現・編集するための共有パッケージである。

`creo-memories/packages/creo-character` で実装された段 1〜2（`CreoPersona` 基本型・気質からの低次パラメータ導出・顔部品描画・`fluffy` シェーダー）を移管しつつ、複数キャラクタータイプへの一般化と段 3〜6（存在軸・感情 3 軸力学＋注意軸・SolidJS 2.0 編集 UI・アクセシビリティ＆WebGL 無し SVG フォールバック）を完成させる。

## 2. Subpath 3 層分離と CSP 境界

消費者アプリが必要な依存だけを読み込めるよう、以下の subpath exports に分離する。

| Subpath | 依存境界 | 責務 |
|---|---|---|
| `.` / `./core` | 純粋 TS（DOM / Three.js / Solid 非依存） | `CharacterType` & `CreoPersona` v1 契約・検証・正規化・URL state、存在軸（段 3）、感情 3 軸力学＋注意軸＋直交合成（段 4）、環境係数＆純粋 SVG モデル導出（段 6） |
| `./three` | `three` + Canvas 2D | `CharacterType.parts`（`puff \| sphere \| ellipsoid \| capsule` × `role`）・`faceLayout`・`shader` からの汎用 3D アクター構築、`WebGLRenderer` ビューポート・背面タブ復帰保護 |
| `./solid` | `solid-js@^2.0.0`, `@solidjs/web@^2.0.0` | `<CreoCharacterStage />`（WebGL + 自動 SVG フォールバック）、`<CreoCharacterSvg />`、`<CreoCharacterEditor />`（段 5） |
| `./styles.css` | CSS（Creo UI トークン参照） | エディタ・ステージ用の静的 CSS クラス（`cu-char-*`） |

### Hub CSP (`script-src 'self'; style-src 'self'`) 互換原則

第一の消費者である `chronista-hub` は `default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' https: data:;` で配信される。このため以下を不変条件とする：

1. `eval` / `new Function` / `blob:` Worker / 外部 URL 取得を一切行わない。
2. Solid コンポーネント（`./solid`）内で **HTML/SVG の inline `style="..."` 属性や動的 `<style>` タグ注入を一切使わない**。レイアウトは `./styles.css` のクラスで定義し、動的な色・位置・不透明度は `<canvas>`、`<input type="color">`、および SVG の XML プレゼンテーション属性（`fill` / `stroke` / `opacity` / `transform`）のみで表現する。

## 3. 直交する状態軸と合成（段 3・段 4・段 6）

「眠いのにカーソルに気づく」「登場中に目で追う」を条件分岐の爆発なしに表現するため、状態機械を 1 つにせず直交する軸を独立に更新し、`composeCharacterFrame()` の 1 箇所で合成する。

- **存在軸（段 3, `presence.ts`）**:
  - 状態: `arriving | present | leaving | away`、登場の拍: `rise -> reveal -> greet -> settled`。
  - 変種: `first`（初回訪問の丁寧な間） / `revisit`（再訪時の短縮登場） / `reenter`（スクロールや背面タブからの再登場）。背面タブで `requestAnimationFrame` が止まっても、時間経過後や可視復帰時に必ず定常不透明度へ着地させ、体が消えたままになる状態を禁止する。
- **感情 3 軸力学（段 4, `emotion.ts`）**:
  - 軸: `kimochi`（しょんぼり ↔ うれしい）、`tension`（まったり ↔ わくわく）、`natsuki`（ひとりの時間 ↔ こっち向き）、各 `[0, 1]`。
  - 時間帯・インタラクション・外部 `setMood()` からの入力を座標への「押し（impulse / target）」として受け、気質（`temperament`）が定める平常点と減衰速度で連続的に戻る。
- **注意軸（段 4, `attention.ts`）**:
  - 状態: `idle | notice | greet | shy`。
  - ポインタ距離・滞在・クリック・タブ復帰から遷移し、視線オフセット・顔の振り向き角・反応表情重みを出力する。放置されれば自然に `idle`（自分の時間）へ戻る。
- **環境適応 & フォールバック（段 6, `composer.ts` / `svgModel.ts`）**:
  - `prefers-reduced-motion: reduce` や `lowPower` 指定時は呼吸・揺れ・ノイズ振幅と頻度を乗算で抑え、静かに佇む姿にする。
  - WebGL 非対応またはコンテキスト初期化失敗時は、空白にせず `buildCharacterSvgModel()` から同じ `CharacterType`・パレット・表情パラメータを反映した `<CreoCharacterSvg />` を描画する。

## 4. やってはいけない

- `./core` から `three`、`solid-js`、またはブラウザ専用グローバル（`window` / `document`）を直接参照する（SSR・Node/Bun 単体テストを壊す）。
- `./solid` の JSX で `style={{ ... }}` や `el.style.*` を使う（`chronista-hub` の `style-src 'self'` CSP に違反する）。
- 色・余白のエディタ UI に生の hex を直書きする（キャラクター自身のパレット値を除き、UI サーフェス・文字・枠線はすべて `--color-*` / `--spacing-*` / `--radius-*` トークンを使う）。
- 手動で `character-v*` タグを打つ（出荷は `nightly -> main` マージ時の `release-tag.yml` + `publish-character.yml` に委譲する）。

## Status log

- 2026-12-21: 3-repo 協調契約 `mem_1CiExojnWA9R9RJ65vCAfL` に基づき `packages/character` 設計・初版実装を開始。
