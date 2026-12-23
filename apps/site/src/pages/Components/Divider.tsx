import {
  bind,
  select,
  signalTarget,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { createSignal } from 'solid-js'
import { ComponentDoc, EditorPlayground } from '../../ui/ComponentDoc'

const PROPS = [
  {
    attr: 'data-orientation',
    values: 'horizontal (default) / vertical',
    def: 'horizontal',
    meaning: '線の方向、 vertical は inline-flex 等の同 row 内で使用',
  },
  {
    attr: 'data-thickness',
    values: 'thin (1px、 default) / thick (2px)',
    def: 'thin',
    meaning: '線の太さ、 強調したい場合 thick',
  },
  {
    attr: 'data-spacing',
    values: 'xs / s / m (default) / l / xl',
    def: 'm',
    meaning: 'spacing 5-step、 margin override',
  },
  {
    attr: 'data-variant',
    values: 'subtle',
    def: '—',
    meaning: 'low-emphasis (bg-subtle 色)、 軽い区切り',
  },
] as const

const TOKENS = [
  { slot: 'background (default)', token: 'color.surface.border' },
  { slot: 'background (subtle)', token: 'color.surface.bg-subtle' },
  { slot: 'thickness (thin/thick)', token: '1px / 2px' },
  { slot: 'margin (xs/s/m/l/xl)', token: 'spacing.{xs/s/m/l/xl}' },
] as const

const CODE = `<!-- Horizontal (default) -->
<hr class="creo-divider" />

<!-- Thick + larger spacing -->
<hr class="creo-divider" data-thickness="thick" data-spacing="l" />

<!-- Subtle (low-emphasis) -->
<hr class="creo-divider" data-variant="subtle" data-spacing="s" />

<!-- Vertical (inline) -->
<div style="display: flex; align-items: center; gap: 8px">
  <span>Home</span>
  <hr class="creo-divider" data-orientation="vertical" data-spacing="xs" />
  <span>Docs</span>
</div>`

type DividerOrientation = 'horizontal' | 'vertical'
type DividerThickness = 'thin' | 'thick'
type DividerSpacing = 'xs' | 's' | 'm' | 'l' | 'xl'
type DividerVariant = 'default' | 'subtle'

export default function Divider() {
  return (
    <ComponentDoc
      title="Divider"
      lead={
        <>
          section 間の視覚的な境界を示す区切り線です。native の <code>&lt;hr&gt;</code> に class
          を付けるだけで a11y（separator role）が自動で確保されます。horizontal（default）/
          vertical、thin / thick、5 段階の spacing、default / subtle variant に対応しています。
        </>
      }
      playgroundHint="playground divider の orientation / thickness / spacing / variant を即時編集できます。"
      preview={
        <>
          <DividerLivePreview />
          <div class="docs-preview-row-label">Horizontal (default)</div>
          <div>
            <p>Section A の content</p>
            <hr class="creo-divider" />
            <p>Section B の content</p>
          </div>

          <div class="docs-preview-row-label">Thick + spacing "l"</div>
          <div>
            <p>Top section</p>
            <hr class="creo-divider" data-thickness="thick" data-spacing="l" />
            <p>Bottom section (大きな視覚分離)</p>
          </div>

          <div class="docs-preview-row-label">Subtle (low-emphasis)</div>
          <div>
            <p>line 1</p>
            <hr class="creo-divider" data-variant="subtle" data-spacing="s" />
            <p>line 2 (軽い区切り)</p>
          </div>

          <div class="docs-preview-row-label">Vertical (inline 内 separator)</div>
          <div
            style={{
              display: 'flex',
              'align-items': 'center',
              gap: 'var(--spacing-s)',
              height: '40px',
            }}
          >
            <span>Home</span>
            <hr class="creo-divider" data-orientation="vertical" data-spacing="xs" />
            <span>Docs</span>
            <hr class="creo-divider" data-orientation="vertical" data-spacing="xs" />
            <span>Components</span>
            <hr class="creo-divider" data-orientation="vertical" data-spacing="xs" />
            <span>Lab</span>
          </div>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      accessibility={[
        <>
          native の <code>&lt;hr&gt;</code> は自動で <code>role="separator"</code> になり、screen
          reader が "separator" として読み上げます。
        </>,
        <>
          vertical 方向でも semantics を維持するため <code>&lt;hr&gt;</code> の使用を推奨します。
        </>,
        'divider を過度に多用しないでください（3〜5 section 以上になる場合は別の layout を検討します）。',
        <>
          装飾目的のみの場合は <code>aria-hidden="true"</code> を付与します。
        </>,
      ]}
      code={CODE}
    />
  )
}

function DividerLivePreview() {
  const [orientation, setOrientation] = createSignal<DividerOrientation>('horizontal')
  const [thickness, setThickness] = createSignal<DividerThickness>('thin')
  const [spacing, setSpacing] = createSignal<DividerSpacing>('m')
  const [variant, setVariant] = createSignal<DividerVariant>('default')

  const binders = [
    bind({
      target: signalTarget('divider.orientation', orientation, (v) =>
        setOrientation(v as DividerOrientation),
      ),
      control: select(['horizontal', 'vertical'] as const),
      placement: { semantic: 'tool', group: 'divider', label: 'Orientation', order: 1 },
    }),
    bind({
      target: signalTarget('divider.thickness', thickness, (v) =>
        setThickness(v as DividerThickness),
      ),
      control: select(['thin', 'thick'] as const),
      placement: { semantic: 'tool', group: 'divider', label: 'Thickness', order: 2 },
    }),
    bind({
      target: signalTarget('divider.spacing', spacing, (v) => setSpacing(v as DividerSpacing)),
      control: select(['xs', 's', 'm', 'l', 'xl'] as const),
      placement: { semantic: 'tool', group: 'divider', label: 'Spacing', order: 3 },
    }),
    bind({
      target: signalTarget('divider.variant', variant, (v) => setVariant(v as DividerVariant)),
      control: select(['default', 'subtle'] as const),
      placement: { semantic: 'tool', group: 'divider', label: 'Variant', order: 4 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'divider-live-preview' })

  return (
    <EditorPlayground>
      <div
        style={{
          display: 'flex',
          'flex-direction': orientation() === 'vertical' ? 'row' : 'column',
          'align-items': 'center',
          'justify-content': 'center',
          width: '100%',
          'max-width': '360px',
          'min-height': '64px',
        }}
      >
        <span>Section A</span>
        <hr
          ref={selectable}
          class="creo-divider"
          data-orientation={orientation()}
          data-thickness={thickness()}
          data-spacing={spacing()}
          data-variant={variant() === 'subtle' ? 'subtle' : undefined}
        />
        <span>Section B</span>
      </div>
    </EditorPlayground>
  )
}
