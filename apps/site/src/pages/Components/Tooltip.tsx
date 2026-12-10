import {
  bind,
  select,
  signalTarget,
  string,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { createSignal } from 'solid-js'
import { ComponentDoc, DocSection, EditorPlayground, PreviewGroup } from '../../ui/ComponentDoc'

const PROPS = [
  {
    attr: 'data-placement (on .creo-tooltip-content)',
    values: 'top / bottom / left / right',
    def: 'top',
    meaning: '出現方向、 親要素の各辺から popup',
  },
] as const

const TOKENS = [
  { slot: 'background', token: 'color.surface.bg-emphasis' },
  { slot: 'text color', token: 'color.text.primary' },
  { slot: 'padding', token: 'spacing.xs × spacing.s' },
  { slot: 'border-radius', token: 'radius.xs' },
  { slot: 'shadow', token: 'shadow.m' },
  { slot: 'font-size', token: 'typography.body.caption' },
  { slot: 'transition', token: '120ms ease (opacity + transform)' },
  { slot: 'max-width', token: '280px (line wrap 防止 + 適切な breakpoint)' },
] as const

const CODE = `<span class="creo-tooltip">
  <button type="button" class="creo-btn" data-variant="ghost">
    Save
  </button>
  <span class="creo-tooltip-content" role="tooltip">
    Save changes (Ctrl+S)
  </span>
</span>

<!-- placement override -->
<span class="creo-tooltip">
  <button type="button" class="creo-btn">Help</button>
  <span class="creo-tooltip-content" role="tooltip" data-placement="bottom">
    Show keyboard shortcuts
  </span>
</span>`

type TooltipPlacement = 'top' | 'bottom' | 'left' | 'right'

export default function Tooltip() {
  return (
    <ComponentDoc
      title="Tooltip"
      lead={
        <>
          hover / focus 時に補足情報を表示する CSS-only popover。 JS 不要、{' '}
          <code>.creo-tooltip</code> wrapper の <code>:hover</code> / <code>:focus-within</code> で{' '}
          <code>.creo-tooltip-content</code> が可視化。 4 placement (top / bottom / left / right) を{' '}
          <code>data-placement</code> で指定可能。
        </>
      }
      playgroundHint="playground tooltip の placement (4 方向) / content を即時編集できる。"
      preview={
        <>
          <TooltipLivePreview />
          <PreviewGroup label="Placements (hover / focus me)">
            <span class="creo-tooltip">
              <button type="button" class="creo-btn" data-variant="secondary">
                Top (default)
              </button>
              <span class="creo-tooltip-content" role="tooltip">
                Tooltip text on top
              </span>
            </span>
            <span class="creo-tooltip">
              <button type="button" class="creo-btn" data-variant="secondary">
                Bottom
              </button>
              <span class="creo-tooltip-content" role="tooltip" data-placement="bottom">
                Bottom placement
              </span>
            </span>
            <span class="creo-tooltip">
              <button type="button" class="creo-btn" data-variant="secondary">
                Left
              </button>
              <span class="creo-tooltip-content" role="tooltip" data-placement="left">
                Left placement
              </span>
            </span>
            <span class="creo-tooltip">
              <button type="button" class="creo-btn" data-variant="secondary">
                Right
              </button>
              <span class="creo-tooltip-content" role="tooltip" data-placement="right">
                Right placement
              </span>
            </span>
          </PreviewGroup>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      accessibility={[
        <>
          content は <code>role="tooltip"</code> を持たせる (screen reader 認識)
        </>,
        <>
          trigger は focusable element に (button / a / input)、 <code>:focus-within</code> で
          keyboard でも展開
        </>,
        <>
          tooltip 内の情報は <strong>必須でない補足</strong> に限定 (隠れて見えない人もいる)
        </>,
        '長文は max-width 280px で line wrap、 それを超えるなら別 component (popover) を検討',
        <>
          <code>prefers-reduced-motion</code> 時は transition 無効 (CSS で fallback)
        </>,
      ]}
      afterAccessibility={
        <DocSection title="Tooltip vs Popover">
          <ul class="docs-bullet-list">
            <li>
              <strong>Tooltip</strong> — hover/focus で出る補足、 <strong>非 interactive</strong>、
              短い text 1 行
            </li>
            <li>
              <strong>Popover</strong> — click で出る、 <strong>interactive</strong> (内部 button /
              link)、 多行 / form / actions
            </li>
            <li>「click したい中身」 があるなら popover、 「読むだけ」 なら tooltip</li>
          </ul>
        </DocSection>
      }
      code={CODE}
    />
  )
}

function TooltipLivePreview() {
  const [placement, setPlacement] = createSignal<TooltipPlacement>('top')
  const [content, setContent] = createSignal('Save changes (Ctrl+S)')

  const binders = [
    bind({
      target: signalTarget('tooltip.placement', placement, (v) =>
        setPlacement(v as TooltipPlacement),
      ),
      control: select(['top', 'bottom', 'left', 'right'] as const),
      placement: { semantic: 'tool', group: 'tooltip', label: 'Placement', order: 1 },
    }),
    bind({
      target: signalTarget('tooltip.content', content, setContent),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Tooltip text', order: 1 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'tooltip-live-preview' })

  return (
    <EditorPlayground>
      <div class="cu-row cu-center" style={{ 'min-height': '120px' }}>
        <span ref={selectable} class="creo-tooltip">
          <button type="button" class="creo-btn" data-variant="secondary">
            Hover / focus me
          </button>
          <span
            class="creo-tooltip-content"
            role="tooltip"
            data-placement={placement() === 'top' ? undefined : placement()}
          >
            {content()}
          </span>
        </span>
      </div>
    </EditorPlayground>
  )
}
