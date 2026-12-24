import {
  applyCharacterTypeToPersona,
  BUILTIN_CHARACTER_CATALOG,
  defaultPersona,
} from '@chronista-club/creo-character'
import { CreoCharacterSvg } from '@chronista-club/creo-character/solid'
import { CUButton } from '@chronista-club/creo-ui/controls'
import { CreoIcon, SHARED } from '@chronista-club/creo-ui-icons'
import { createMemo, createSignal, For } from 'solid-js'
import CodeBlock from '../../ui/CodeBlock'
import { A } from '../../ui/RouterLink'

export default function CharacterPage() {
  const [selectedTypeId, setSelectedTypeId] = createSignal(BUILTIN_CHARACTER_CATALOG[0].typeId)

  const persona = createMemo(() => {
    const target = BUILTIN_CHARACTER_CATALOG.find((t) => t.typeId === selectedTypeId())
    return target ? applyCharacterTypeToPersona(defaultPersona, target) : defaultPersona
  })

  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Shells &amp; Packages · Character</p>
        <h1>Creo Character — CreoPersona v1</h1>
        <p class="docs-page-lead">
          <code>@chronista-club/creo-character</code> は、<code>CreoPersona</code> v1 レシピと
          カタログ（<code>BUILTIN_CHARACTER_CATALOG</code>）から、同じ性格・造形・振る舞いの
          キャラクターを SVG / Three.js / Solid エディタとして再現するパッケージです。
        </p>
      </header>

      <section>
        <h2 class="docs-section-title">内蔵カタログのライブ SVG プレビュー</h2>
        <div class="creo-card cu-col cu-gap-m" data-variant="outlined" data-padding="l">
          <div class="cu-row cu-wrap cu-gap-xs">
            <For each={BUILTIN_CHARACTER_CATALOG}>
              {(item) => (
                <CUButton
                  variant={selectedTypeId() === item.typeId ? 'primary' : 'secondary'}
                  size="s"
                  pressed={selectedTypeId() === item.typeId}
                  onClick={() => setSelectedTypeId(item.typeId)}
                >
                  {item.name}
                </CUButton>
              )}
            </For>
          </div>
          <div class="docs-char-preview">
            <CreoCharacterSvg persona={persona()} ariaLabel={persona().name} />
          </div>
          <div class="cu-row cu-center cu-gap-s">
            <span class="creo-badge" data-size="s">
              type: {selectedTypeId()}
            </span>
            <A class="cu-row cu-center cu-gap-xs" href="/lab/character">
              <span>フルエディタ（Character Lab）を開く</span>
              <CreoIcon name={SHARED.arrowRight} size={14} />
            </A>
          </div>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">3 つの Subpath Exports</h2>
        <CodeBlock
          code={`import { defaultPersona } from '@chronista-club/creo-character'          // ゼロ依存コア
import { createCharacterActor } from '@chronista-club/creo-character/three' // Three.js 3D
import { CreoCharacterEditor, CreoCharacterStage, CreoCharacterSvg } from '@chronista-club/creo-character/solid'
import '@chronista-club/creo-character/styles.css'`}
        />
      </section>
    </>
  )
}
