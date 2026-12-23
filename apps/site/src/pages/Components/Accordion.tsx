import {
  bind,
  boolean,
  select,
  signalTarget,
  string,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { createSignal } from 'solid-js'
import { ComponentDoc, EditorPlayground } from '../../ui/ComponentDoc'

const PROPS = [
  {
    attr: 'data-variant',
    values: 'default (bordered) / subtle',
    def: 'default',
    meaning: 'bordered は 各 item border + radius、 subtle は border なしで minimal',
  },
  {
    attr: 'open (on <details>)',
    values: '(boolean attribute)',
    def: '—',
    meaning: 'native HTML、 初期 expand state',
  },
  {
    attr: 'name (on <details>)',
    values: '(string)',
    def: '—',
    meaning: '同 name の details で「1 つだけ open」 (exclusive accordion、 Chrome 120+)',
  },
] as const

const TOKENS = [
  { slot: 'border (bordered)', token: 'color.surface.border 1px' },
  { slot: 'border-radius', token: 'radius.m' },
  { slot: 'summary padding', token: 'spacing.s × spacing.m' },
  { slot: 'content padding', token: 'spacing.m × spacing.m' },
  { slot: 'chevron', token: '→ rotate 90deg on [open]、 transition motion.duration.fast' },
  { slot: 'background (open)', token: 'color.surface.surface' },
] as const

const CODE = `<!-- .creo-accordion は details 1 つ = 1 disclosure に付ける。
     複数並べるときは container で包まず、そのまま並べる
     (margin-bottom が間隔を作る)。 -->
<details class="creo-accordion" open>
  <summary class="creo-accordion-summary">
    <span class="creo-accordion-title">Frame system</span>
  </summary>
  <div class="creo-accordion-content">
    <p>3D Frame system protocol — ...</p>
  </div>
</details>
<details class="creo-accordion">
  <summary class="creo-accordion-summary">
    <span class="creo-accordion-title">Editor Mode</span>
  </summary>
  <div class="creo-accordion-content">
    ...
  </div>
</details>

<!-- subtle variant は各 details に付ける -->
<details class="creo-accordion" data-variant="subtle">...</details>

<!-- Exclusive (Chrome 120+: name attribute) -->
<details class="creo-accordion" name="faq" open><summary>...</summary>...</details>
<details class="creo-accordion" name="faq"><summary>...</summary>...</details>
<details class="creo-accordion" name="faq"><summary>...</summary>...</details>`

type AccordionVariant = 'bordered' | 'subtle'

export default function Accordion() {
  return (
    <ComponentDoc
      title="Accordion"
      lead={
        <>
          折りたたみ可能なコンテンツパネルです。native の <code>&lt;details&gt;</code> +{' '}
          <code>&lt;summary&gt;</code> により、a11y・keyboard 操作・animation を browser に任せる
          JS-zero 実装です。<code>name</code> 属性 (Chrome 120+) を使えば、exclusive accordion （1
          つだけ open）にも native で対応できます。chevron の回転も CSS-only で実現しています。
        </>
      }
      playgroundHint="playground accordion の variant / exclusive / open state / title を即時編集できます。"
      preview={
        <>
          <AccordionLivePreview />
          <div class="docs-preview-row-label">Default (bordered)</div>
          {/* .creo-accordion は details 1 つ = 1 disclosure に付ける (container ではない) */}
          <details class="creo-accordion" open>
            <summary class="creo-accordion-summary">
              <span class="creo-accordion-title">Frame system</span>
            </summary>
            <div class="creo-accordion-content">
              <p>
                3D Frame system protocol — 名前付き spatial container + slot binding です。view
                component が slot に bind され、setFrame() で morph をトリガーします。
              </p>
            </div>
          </details>
          <details class="creo-accordion">
            <summary class="creo-accordion-summary">
              <span class="creo-accordion-title">Editor Mode</span>
            </summary>
            <div class="creo-accordion-content">
              <p>
                universal Editor Mode protocol — field 宣言 / 4 方向 layout / Content 非侵襲性 / AI
                agent access を備えています。
              </p>
            </div>
          </details>
          <details class="creo-accordion">
            <summary class="creo-accordion-summary">
              <span class="creo-accordion-title">Vision input</span>
            </summary>
            <div class="creo-accordion-content">
              <p>
                Webcam motion capture (MediaPipe) による on-device only 実装です。Apple Vision Pro
                の思想に基づき、gesture は keyboard/mouse の上に乗る fluent input layer
                として扱い、primary 化しません。
              </p>
            </div>
          </details>

          <div class="docs-preview-row-label">Subtle variant</div>
          <details class="creo-accordion" data-variant="subtle">
            <summary class="creo-accordion-summary">
              <span class="creo-accordion-title">FAQ 1</span>
            </summary>
            <div class="creo-accordion-content">
              <p>Subtle variant — border なしの minimal な表現で、dense info 群に適しています。</p>
            </div>
          </details>
          <details class="creo-accordion" data-variant="subtle">
            <summary class="creo-accordion-summary">
              <span class="creo-accordion-title">FAQ 2</span>
            </summary>
            <div class="creo-accordion-content">
              <p>長い content が下に展開され、click で toggle できます。</p>
            </div>
          </details>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      accessibility={[
        <>
          native の <code>&lt;details&gt;</code> + <code>&lt;summary&gt;</code> により、keyboard /
          screen reader / open-close は全 browser で自動対応します。
        </>,
        'summary には icon 単独ではなく、識別性のために必ず文字 title を含めます。',
        <>
          exclusive（1 つだけ open）は <code>name</code> 属性（Chrome 120+ / Safari TP）で指定し、
          未対応 browser では通常の accordion として動作します（graceful fallback）。
        </>,
        '長い content（画面の 80% 以上）は accordion ではなく別 page や dialog の利用を検討してください。',
        'focus は summary に当たり、content はその下に配置されるため、自然な Tab 順になります。',
      ]}
      code={CODE}
    />
  )
}

function AccordionLivePreview() {
  const [variant, setVariant] = createSignal<AccordionVariant>('bordered')
  const [exclusive, setExclusive] = createSignal(false)
  const [firstOpen, setFirstOpen] = createSignal(true)
  const [title, setTitle] = createSignal('Frame system')

  const binders = [
    bind({
      target: signalTarget('accordion.variant', variant, (v) => setVariant(v as AccordionVariant)),
      control: select(['bordered', 'subtle'] as const),
      placement: { semantic: 'tool', group: 'accordion', label: 'Variant', order: 1 },
    }),
    bind({
      target: signalTarget('accordion.exclusive', exclusive, setExclusive),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'accordion', label: 'Exclusive (name attr)', order: 2 },
    }),
    bind({
      target: signalTarget('accordion.firstOpen', firstOpen, setFirstOpen),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'accordion', label: 'First item open', order: 3 },
    }),
    bind({
      target: signalTarget('accordion.title', title, setTitle),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'First item title', order: 1 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'accordion-live-preview' })
  const groupName = () => (exclusive() ? 'accordion-playground' : undefined)

  return (
    <EditorPlayground>
      <div ref={selectable} style={{ width: '100%', 'max-width': '480px' }}>
        <details
          class="creo-accordion"
          data-variant={variant()}
          name={groupName()}
          open={firstOpen()}
        >
          <summary class="creo-accordion-summary">
            <span class="creo-accordion-title">{title()}</span>
          </summary>
          <div class="creo-accordion-content">
            <p>
              3D Frame system protocol — 名前付き spatial container + slot binding です。setFrame()
              で morph をトリガーします。
            </p>
          </div>
        </details>
        <details class="creo-accordion" data-variant={variant()} name={groupName()}>
          <summary class="creo-accordion-summary">
            <span class="creo-accordion-title">Editor Mode</span>
          </summary>
          <div class="creo-accordion-content">
            <p>
              universal Editor Mode protocol — field 宣言 / 4 方向 layout / Content
              非侵襲性を備えています。
            </p>
          </div>
        </details>
        <details class="creo-accordion" data-variant={variant()} name={groupName()}>
          <summary class="creo-accordion-summary">
            <span class="creo-accordion-title">Vision input</span>
          </summary>
          <div class="creo-accordion-content">
            <p>
              Webcam motion capture + on-device only です。gesture は fluent input layer
              として動作します。
            </p>
          </div>
        </details>
      </div>
    </EditorPlayground>
  )
}
