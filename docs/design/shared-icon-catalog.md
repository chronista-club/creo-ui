# 共通アイコンカタログ

> **Status**: Draft
> **Related**: `mem_1Ci35GQx5jB83hTj2kuiEq`（裁定）、`mem_1Ci35GZLbuBEr1x6Eqzx92`（実装）、[GPUI](04-gpui-native-layer.md)
> **対象**: `icons/`、`scripts/build-icons.ts`、`packages/icons-web/`、`packages/swift/`、`packages/gpui/src/primitives/icon.rs`、`Package.swift`

## 意味名と素材の正本

SF Symbols の OS 固有名をデザイントークンの正本にすると、同じ操作でも環境ごとに絵柄が変わる。
CreoUI は `icons/catalog.json` の意味名（`search` / `microphone` / `stop` 等）と
`icons/svg/*.svg` の Phosphor ベクター素材を一つの正本として保持する。
既存 GPUI の公式 Phosphor 69 素材を移し、ライセンスと元ファイル対応を残す。

寸法・色の数値は従来の `tokens/**/*.json` が正本で、カタログは名前と形だけを扱う。
Phosphor regular / fill は塗りつぶし輪郭で表現されるため、platform 側の stroke 幅変更はしない。
既存 fill の意味名（`star-fill` 等）は独立した形として維持する。

## 配布

`bun run build:icons` は同じ SVG から以下を生成する。出力はすべて commit する。

| platform | 出力と描画 |
| --- | --- |
| Web | `src/generated/catalog.ts` の `SHARED` と SVG body を `creo:` prefix で Iconify にローカル登録 |
| Swift | `Generated/CreoIconName.swift` の意味名と SwiftUI `Path` を `CreoIcon` / `CreoIconShape` で描画 |
| GPUI | `icon_data.rs` の SVG bytes を既存 `CreoIconName::svg_bytes()` が参照 |

Swift は生成時だけ `svgpath` を使い、相対座標・楕円弧・短縮曲線を絶対座標の曲線へ展開する。
実行時の SVG parser・ネットワーク・SF Symbols fallback は持たない。
座標の Y 軸は SVG / SwiftUI とも下向き。複数 subpath と nonzero fill を維持し、非正方形の
領域でも短辺に合わせて中央に描画する。楕円弧の cubic 近似と数値6桁丸めは生成時のみ。

`registry/system` 単独 import でも共有登録 module を読み込み、自前の `iconify-icon` に
`SYSTEM` の値を渡せる公開 subpath 契約を維持する。登録は module cache で一度だけ行う。

Web の既存 `IconName` 直接指定や専門 registry は維持する。`SYSTEM` の対応する操作は共有素材を
参照し、既存の `remove` は共有素材未収録のため従来の MingCute を維持する。
すべての consumer の既存 SF Symbols / Iconify 直接指定を一括置換する変更ではない。
今後新しい共有操作を追加する際はカタログへ素材を加え、三者を一緒に生成する。

SPM は root `Package.swift` で既存 `CreoUI` product を公開する。既存の `packages/swift`
path 導入を維持し、Git URL 導入は manifest を含む revision に固定する。
独立 package tag を semver として扱う release の変更は含めない。

## 検証

- `bun run check:icons` / `bun test scripts/build-icons.test.ts`: 生成物の鮮度、全69素材の
  Web/GPUIのパス一致、共有操作名、root/nested SPM source の一致。
- `mise run ci:swift`: 全 Swift tests と、穴のある subpath、検索の arc、マイクの Y 方向、
  非正方形の中央配置を検証。
- GPUI の既存 resvg 全69素材ラスタライズ検査を維持。
- Web typecheck / icons-web build で既存 `IconName` と export の互換を確認。

## Status log

- 2026-12-15: iOS 入力 UI 改善に合わせ、SF Symbols を正本にせず全 platform を同じ Phosphor
  素材へ揃える裁定を実装。共有カタログ・生成・Swift consumer API・SPM root 導入を追加。
