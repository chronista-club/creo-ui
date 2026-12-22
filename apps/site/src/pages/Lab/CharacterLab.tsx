import { defaultPersona } from '@chronista-club/creo-character'
import { CreoCharacterEditor } from '@chronista-club/creo-character/solid'

export default function CharacterLab() {
  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Lab · Character</p>
        <h1>Character stage</h1>
        <p class="docs-page-lead">
          <code>@chronista-club/creo-character/solid</code> の <code>CreoCharacterEditor</code> を
          そのまま組み込んだプレイグラウンドです。タイプ・表情・動きのパラメータを変更すると、
          リアルタイムに反映されます。
        </p>
      </header>

      <section class="creo-card" data-variant="outlined" data-padding="m">
        <CreoCharacterEditor initialValue={defaultPersona} />
      </section>
    </>
  )
}
