import {
  bind,
  boolean,
  select,
  signalTarget,
  string,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { createSignal } from 'solid-js'
import { ComponentDoc, DocSection, EditorPlayground } from '../../ui/ComponentDoc'

const PROPS = [
  {
    attr: 'data-size',
    values: 's / m / l',
    def: 'm',
    meaning: 'option padding scale、 5 tier convention',
  },
  {
    attr: 'data-width',
    values: 'full',
    def: 'auto',
    meaning: 'container 幅 100% に拡張、 mobile / fixed-width contexts 用',
  },
  {
    attr: 'role="radiogroup" + role="radio"',
    values: 'WAI-ARIA',
    def: '—',
    meaning: '排他選択 group、 radio 入力 (visual 別だが a11y 同じ)',
  },
] as const

const TOKENS = [
  { slot: 'track bg', token: 'color.surface.bg-subtle' },
  { slot: 'option (selected) bg', token: 'color.surface.surface + shadow.s' },
  { slot: 'option text (selected)', token: 'color.text.primary' },
  { slot: 'option text (unselected)', token: 'color.text.secondary' },
  { slot: 'border-radius (track)', token: 'radius.m' },
  { slot: 'border-radius (option)', token: 'radius.s' },
  { slot: 'transition', token: 'motion.duration.fast' },
] as const

const CODE = `<div class="creo-segmented" role="radiogroup" aria-label="View mode">
  <label class="creo-segmented-option">
    <input type="radio" name="view" value="day" checked />
    <span>Day</span>
  </label>
  <label class="creo-segmented-option">
    <input type="radio" name="view" value="week" />
    <span>Week</span>
  </label>
  <label class="creo-segmented-option">
    <input type="radio" name="view" value="month" />
    <span>Month</span>
  </label>
</div>

<!-- Full width -->
<div class="creo-segmented" data-width="full" role="radiogroup" aria-label="Theme">
  ...
</div>`

type SegmentedSize = 's' | 'm' | 'l'
type SegmentedValue = 'day' | 'week' | 'month' | 'year'

export default function Segmented() {
  return (
    <ComponentDoc
      title="Segmented"
      lead={
        <>
          Mutually exclusive options bar (SwiftUI Picker / iOS UISegmentedControl 系) です。radio
          group の semantic を持ちつつ、視覚的に「同 group の選択肢」を一目で示す pill / capsule
          design です。同 name の <code>&lt;input type="radio"&gt;</code> + visually-hidden で a11y
          を確保しつつ custom visual を描きます。
        </>
      }
      playgroundHint="playground segmented の selected / size / width / option label を即時編集できます。"
      preview={
        <>
          <SegmentedLivePreview />
          <div class="docs-preview-row-label">Default</div>
          <div class="creo-segmented" role="radiogroup" aria-label="View mode">
            <label class="creo-segmented-option">
              <input type="radio" name="seg-1" value="day" checked />
              <span>Day</span>
            </label>
            <label class="creo-segmented-option">
              <input type="radio" name="seg-1" value="week" />
              <span>Week</span>
            </label>
            <label class="creo-segmented-option">
              <input type="radio" name="seg-1" value="month" />
              <span>Month</span>
            </label>
            <label class="creo-segmented-option">
              <input type="radio" name="seg-1" value="year" />
              <span>Year</span>
            </label>
          </div>

          <div class="docs-preview-row-label">Sizes</div>
          <div class="creo-segmented" data-size="s" role="radiogroup" aria-label="size s">
            <label class="creo-segmented-option">
              <input type="radio" name="seg-2" value="a" checked />
              <span>s</span>
            </label>
            <label class="creo-segmented-option">
              <input type="radio" name="seg-2" value="b" />
              <span>Compact</span>
            </label>
          </div>
          <div class="creo-segmented" data-size="l" role="radiogroup" aria-label="size l">
            <label class="creo-segmented-option">
              <input type="radio" name="seg-3" value="a" checked />
              <span>l</span>
            </label>
            <label class="creo-segmented-option">
              <input type="radio" name="seg-3" value="b" />
              <span>Hero</span>
            </label>
          </div>

          <div class="docs-preview-row-label">Width full</div>
          <div class="creo-segmented" data-width="full" role="radiogroup" aria-label="full width">
            <label class="creo-segmented-option">
              <input type="radio" name="seg-4" value="a" checked />
              <span>Light</span>
            </label>
            <label class="creo-segmented-option">
              <input type="radio" name="seg-4" value="b" />
              <span>Dark</span>
            </label>
            <label class="creo-segmented-option">
              <input type="radio" name="seg-4" value="c" />
              <span>Auto</span>
            </label>
          </div>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      beforeAccessibility={
        <DocSection title="Segmented vs Tabs vs Radio">
          <ul class="docs-bullet-list">
            <li>
              <strong>Segmented</strong> — 2-5 個の compact toggle で、同位の view mode 切替 (Day/
              Week) に使い、即時反映されます。
            </li>
            <li>
              <strong>Tabs</strong> — 関連 view 群の navigation で、panel 切替を伴う multi-section
              content に使います。
            </li>
            <li>
              <strong>Radio</strong> — form の中の排他選択で、submit で反映される文字 list
              形式です。
            </li>
          </ul>
        </DocSection>
      }
      accessibility={[
        <>
          wrapper に <code>role="radiogroup"</code> + <code>aria-label</code> を指定し、各 option は
          native radio input にします。
        </>,
        'radio input は visually-hidden とし、visual は label の wrapper で描画します。',
        'keyboard arrow navigation は native radio の挙動です (browser 自動)。',
        'option 数 ≤ 5 が理想で、6+ なら別 navigation pattern (select / tabs) を検討します。',
      ]}
      code={CODE}
    />
  )
}

function SegmentedLivePreview() {
  const [value, setValue] = createSignal<SegmentedValue>('day')
  const [size, setSize] = createSignal<SegmentedSize>('m')
  const [fullWidth, setFullWidth] = createSignal(false)
  const [firstLabel, setFirstLabel] = createSignal('Day')

  const binders = [
    bind({
      target: signalTarget('segmented.value', value, (v) => setValue(v as SegmentedValue)),
      control: select(['day', 'week', 'month', 'year'] as const),
      placement: { semantic: 'tool', group: 'segmented', label: 'Selected', order: 1 },
    }),
    bind({
      target: signalTarget('segmented.size', size, (v) => setSize(v as SegmentedSize)),
      control: select(['s', 'm', 'l'] as const),
      placement: { semantic: 'tool', group: 'segmented', label: 'Size', order: 2 },
    }),
    bind({
      target: signalTarget('segmented.fullWidth', fullWidth, setFullWidth),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'segmented', label: 'Full width', order: 3 },
    }),
    bind({
      target: signalTarget('segmented.firstLabel', firstLabel, setFirstLabel),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'First option label', order: 1 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'segmented-live-preview' })

  const options: { value: SegmentedValue; label: () => string }[] = [
    { value: 'day', label: firstLabel },
    { value: 'week', label: () => 'Week' },
    { value: 'month', label: () => 'Month' },
    { value: 'year', label: () => 'Year' },
  ]

  return (
    <EditorPlayground>
      <div
        class="creo-segmented"
        data-size={size()}
        data-width={fullWidth() ? 'full' : undefined}
        role="radiogroup"
        aria-label="Playground view mode"
        ref={selectable}
      >
        {options.map((o) => (
          <label class="creo-segmented-option">
            <input
              type="radio"
              name="seg-playground"
              value={o.value}
              checked={value() === o.value}
              onChange={() => setValue(o.value)}
            />
            <span>{o.label()}</span>
          </label>
        ))}
      </div>
    </EditorPlayground>
  )
}
