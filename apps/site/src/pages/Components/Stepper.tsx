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
    values: 'horizontal / vertical',
    def: 'horizontal',
    meaning: 'step の並び方向、 horizontal は wizard、 vertical は 詳細工程',
  },
  {
    attr: 'data-state (on item)',
    values: 'completed / current / pending / error',
    def: 'pending',
    meaning: 'item の進行状態、 marker + connector に色 hint',
  },
] as const

const TOKENS = [
  { slot: 'marker (pending)', token: 'color.surface.bg-subtle + border' },
  { slot: 'marker (current)', token: 'color.brand.primary + ring' },
  { slot: 'marker (completed)', token: 'color.brand.primary' },
  { slot: 'marker (error)', token: 'color.semantic.error' },
  { slot: 'connector (between completed)', token: 'color.brand.primary' },
  { slot: 'connector (rest)', token: 'color.surface.border' },
  { slot: 'label', token: 'color.text.primary' },
  { slot: 'description', token: 'color.text.secondary' },
] as const

const CODE = `<ol class="creo-stepper">
  <li class="creo-stepper-item" data-status="completed">
    <span class="creo-stepper-marker" aria-hidden="true">✓</span>
    <div>
      <div class="creo-stepper-label">Account</div>
      <div class="creo-stepper-description">Email verified</div>
    </div>
  </li>
  <li class="creo-stepper-item" data-status="current" aria-current="step">
    <span class="creo-stepper-marker" aria-hidden="true">2</span>
    <div>
      <div class="creo-stepper-label">Profile</div>
    </div>
  </li>
  <li class="creo-stepper-item" data-status="pending">
    <span class="creo-stepper-marker" aria-hidden="true">3</span>
    <div>
      <div class="creo-stepper-label">Confirm</div>
    </div>
  </li>
</ol>

<!-- Vertical -->
<ol class="creo-stepper" data-orientation="vertical">
  ...
</ol>`

type StepperOrientation = 'horizontal' | 'vertical'
type StepperCurrent = '1' | '2' | '3' | '4'

export default function Stepper() {
  return (
    <ComponentDoc
      title="Stepper"
      lead="多 step process の進行状況 indicator です。wizard form / multi-stage upload / onboarding flow の進捗を可視化します。horizontal (浅い flow) と vertical (深い process) の 2 orientation があり、各 step は 4 state (completed / current / pending / error) を持ち、marker + connector の色で進行を示します。"
      playgroundHint="playground stepper の orientation / current step を即時編集できます。"
      preview={
        <>
          <StepperLivePreview />
          <div class="docs-preview-row-label">Horizontal (default)</div>
          <ol class="creo-stepper">
            <li class="creo-stepper-item" data-status="completed">
              <span class="creo-stepper-marker" aria-hidden="true">
                ✓
              </span>
              <div>
                <div class="creo-stepper-label">Account</div>
                <div class="creo-stepper-description">Email verified</div>
              </div>
            </li>
            <li class="creo-stepper-item" data-status="completed">
              <span class="creo-stepper-marker" aria-hidden="true">
                ✓
              </span>
              <div>
                <div class="creo-stepper-label">Profile</div>
                <div class="creo-stepper-description">Filled</div>
              </div>
            </li>
            <li class="creo-stepper-item" data-status="current" aria-current="step">
              <span class="creo-stepper-marker" aria-hidden="true">
                3
              </span>
              <div>
                <div class="creo-stepper-label">Payment</div>
                <div class="creo-stepper-description">In progress</div>
              </div>
            </li>
            <li class="creo-stepper-item" data-status="pending">
              <span class="creo-stepper-marker" aria-hidden="true">
                4
              </span>
              <div>
                <div class="creo-stepper-label">Confirm</div>
                <div class="creo-stepper-description">—</div>
              </div>
            </li>
          </ol>

          <div class="docs-preview-row-label">Vertical (with error step)</div>
          <ol class="creo-stepper" data-orientation="vertical">
            <li class="creo-stepper-item" data-status="completed">
              <span class="creo-stepper-marker" aria-hidden="true">
                ✓
              </span>
              <div>
                <div class="creo-stepper-label">Upload file</div>
                <div class="creo-stepper-description">avatar.png (3.2 KB)</div>
              </div>
            </li>
            <li class="creo-stepper-item" data-status="error">
              <span class="creo-stepper-marker" aria-hidden="true">
                ✕
              </span>
              <div>
                <div class="creo-stepper-label">Process image</div>
                <div class="creo-stepper-description">Failed: dimensions exceed 2048×2048</div>
              </div>
            </li>
            <li class="creo-stepper-item" data-status="pending">
              <span class="creo-stepper-marker" aria-hidden="true">
                3
              </span>
              <div>
                <div class="creo-stepper-label">Save profile</div>
                <div class="creo-stepper-description">—</div>
              </div>
            </li>
          </ol>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      accessibility={[
        <>
          wrapper は <code>&lt;ol&gt;</code> にし、順序付き list で進行性を semantic に表します。
        </>,
        <>
          current step に <code>aria-current="step"</code> を付与し、screen reader
          が現位置を読み上げられるようにします。
        </>,
        <>
          marker は <code>aria-hidden</code> にし、状態は label + description で伝達します。
        </>,
        'error state は色 only でなく ✕ icon + 文字説明を併用します。',
        'step 数 ≤ 5 が理想です。7+ なら deeper hierarchy または progress bar を検討します。',
      ]}
      code={CODE}
    />
  )
}

function StepperLivePreview() {
  const [orientation, setOrientation] = createSignal<StepperOrientation>('horizontal')
  const [current, setCurrent] = createSignal<StepperCurrent>('2')

  const binders = [
    bind({
      target: signalTarget('stepper.orientation', orientation, (v) =>
        setOrientation(v as StepperOrientation),
      ),
      control: select(['horizontal', 'vertical'] as const),
      placement: { semantic: 'tool', group: 'stepper', label: 'Orientation', order: 1 },
    }),
    bind({
      target: signalTarget('stepper.current', current, (v) => setCurrent(v as StepperCurrent)),
      control: select(['1', '2', '3', '4'] as const),
      placement: { semantic: 'tool', group: 'stepper', label: 'Current step', order: 2 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'stepper-live-preview' })

  const stateOf = (n: number): 'completed' | 'current' | 'pending' => {
    const c = Number(current())
    if (n < c) return 'completed'
    if (n === c) return 'current'
    return 'pending'
  }
  const markerOf = (n: number): string => {
    if (stateOf(n) === 'completed') return '✓'
    return String(n)
  }

  return (
    <EditorPlayground>
      <ol
        ref={selectable}
        class="creo-stepper"
        data-orientation={orientation() === 'horizontal' ? undefined : orientation()}
      >
        <li class="creo-stepper-item" data-status={stateOf(1)}>
          <span class="creo-stepper-marker" aria-hidden="true">
            {markerOf(1)}
          </span>
          <div>
            <div class="creo-stepper-label">Account</div>
          </div>
        </li>
        <li class="creo-stepper-item" data-status={stateOf(2)}>
          <span class="creo-stepper-marker" aria-hidden="true">
            {markerOf(2)}
          </span>
          <div>
            <div class="creo-stepper-label">Profile</div>
          </div>
        </li>
        <li class="creo-stepper-item" data-status={stateOf(3)}>
          <span class="creo-stepper-marker" aria-hidden="true">
            {markerOf(3)}
          </span>
          <div>
            <div class="creo-stepper-label">Payment</div>
          </div>
        </li>
        <li class="creo-stepper-item" data-status={stateOf(4)}>
          <span class="creo-stepper-marker" aria-hidden="true">
            {markerOf(4)}
          </span>
          <div>
            <div class="creo-stepper-label">Confirm</div>
          </div>
        </li>
      </ol>
    </EditorPlayground>
  )
}
