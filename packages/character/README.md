# `@chronista-club/creo-character`

`CreoPersona` v1 レシピと `CharacterType` カタログ（`character-catalog.v1.json`）から、Web 上のどこでも同じ性格・造形・振る舞いのキャラクターを再現・編集するランタイムおよび SolidJS 2 UI パッケージです。

## Subpath Exports

| Import | 依存 | 用途 |
|---|---|---|
| `@chronista-club/creo-character` / `./core` | ゼロ（DOM / Three / Solid 非依存） | `CharacterType`・`CreoPersona` v1 検証・正規化・URL state、存在軸（段 3）、感情 3 軸＋注意軸＋直交合成（段 4）、環境係数・SVG モデル（段 6） |
| `@chronista-club/creo-character/three` | `three` | `createCharacterActor` / `mountCharacterViewport` / `createCreoKun`（3D 描画） |
| `@chronista-club/creo-character/solid` | `solid-js@^2.0.0`, `@solidjs/web@^2.0.0` | `<CreoCharacterStage />`, `<CreoCharacterSvg />`, `<CreoCharacterEditor />` |
| `@chronista-club/creo-character/styles.css` | CSS（Creo UI トークン参照） | `script-src 'self'; style-src 'self'` CSP 完全互換スタイル |

## 基本的な使い方（SolidJS 2 + Hub / Web）

```tsx
import { defaultPersona } from '@chronista-club/creo-character'
import { CreoCharacterEditor, CreoCharacterStage } from '@chronista-club/creo-character/solid'
import '@chronista-club/creo-character/styles.css'

export function PersonaPage() {
  return (
    <CreoCharacterEditor
      initialValue={defaultPersona}
      syncUrlParam="p"
      saveLabel="Hub に保存"
      onSave={async (persona) => {
        // Unison account.SetPersona 等へ保存
      }}
    />
  )
}
```

詳細な設計と状態軸の仕様は [`docs/design/creo-character.md`](../../docs/design/creo-character.md) を参照してください。
