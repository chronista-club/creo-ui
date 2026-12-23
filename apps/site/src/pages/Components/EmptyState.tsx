import {
  bind,
  boolean,
  select,
  signalTarget,
  string,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { createSignal, Show } from 'solid-js'
import { ComponentDoc, DocSection, EditorPlayground } from '../../ui/ComponentDoc'

const PROPS = [
  {
    attr: 'data-size',
    values: 's / m / l',
    def: 'm',
    meaning: 'icon + text scale (compact list = s、 main page = m、 hero = l、 5 tier convention)',
  },
] as const

const TOKENS = [
  { slot: 'icon size (s/m/l)', token: 'typography.icon.{m/l/xl} = 40 / 64 / 96 px' },
  { slot: 'icon color', token: 'color.text.tertiary' },
  { slot: 'title', token: 'color.text.primary、 weight.semibold' },
  { slot: 'description', token: 'color.text.secondary' },
  { slot: 'gap (icon → title → desc → actions)', token: 'spacing.s' },
  { slot: 'padding (page-level)', token: 'spacing.xl × spacing.m' },
  { slot: 'max-width', token: '480px (text wrap)' },
] as const

const CODE = `<div class="creo-empty-state">
  <div class="creo-empty-state-icon" aria-hidden="true">📁</div>
  <h3 class="creo-empty-state-title">No projects yet</h3>
  <p class="creo-empty-state-description">
    最初の project を作って始めましょう。
  </p>
  <div class="creo-empty-state-actions">
    <button type="button" class="creo-btn" data-variant="primary">
      Create project
    </button>
    <button type="button" class="creo-btn" data-variant="ghost">
      Read docs
    </button>
  </div>
</div>

<!-- Compact (s) for inline empty -->
<div class="creo-empty-state" data-size="s">
  ...
</div>`

type EmptyStateSize = 's' | 'm' | 'l'

export default function EmptyState() {
  return (
    <ComponentDoc
      title="Empty state"
      lead="データ不在・検索結果 0 件・初回 onboarding などの「何もない状態」を、意味のある画面に変える UI です。icon + title + description + action(s) の 4 パートで構成し、user に「何が起きたか」と「次に何ができるか」を一目で伝えて、行き止まりではなく次の行動への入口にします。"
      playgroundHint="playground empty state の size / actions / icon / title / description を即時編集できます。"
      preview={
        <>
          <EmptyStateLivePreview />
          <div class="docs-preview-row-label">First-time / no items yet</div>
          <div class="creo-empty-state">
            <div class="creo-empty-state-icon" aria-hidden="true">
              📁
            </div>
            <h3 class="creo-empty-state-title">No projects yet</h3>
            <p class="creo-empty-state-description">
              最初の project を作って始めましょう。token / component / docs を一元管理できます。
            </p>
            <div class="creo-empty-state-actions">
              <button type="button" class="creo-btn" data-variant="primary">
                Create project
              </button>
              <button type="button" class="creo-btn" data-variant="ghost">
                Read docs
              </button>
            </div>
          </div>

          <div class="docs-preview-row-label">Search no results</div>
          <div class="creo-empty-state" data-size="s">
            <div class="creo-empty-state-icon" aria-hidden="true">
              🔍
            </div>
            <h3 class="creo-empty-state-title">No results for "xyz"</h3>
            <p class="creo-empty-state-description">
              別の keyword で再検索するか、 filter を緩めてください。
            </p>
            <div class="creo-empty-state-actions">
              <button type="button" class="creo-btn" data-variant="secondary" data-size="s">
                Clear filters
              </button>
            </div>
          </div>

          <div class="docs-preview-row-label">Hero / page-level</div>
          <div class="creo-empty-state" data-size="l">
            <div class="creo-empty-state-icon" aria-hidden="true">
              ✨
            </div>
            <h3 class="creo-empty-state-title">Welcome to creo-ui</h3>
            <p class="creo-empty-state-description">
              token-driven な multi-platform design system です。まず Foundations から見るか、直接
              Components catalog を探索できます。
            </p>
            <div class="creo-empty-state-actions">
              <button type="button" class="creo-btn" data-variant="primary">
                Get started
              </button>
              <button type="button" class="creo-btn" data-variant="secondary">
                Components
              </button>
            </div>
          </div>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      beforeAccessibility={
        <DocSection title="3 use cases">
          <ul class="docs-bullet-list">
            <li>
              <strong>First-time</strong> — まだデータがない初回状態で、onboarding を兼ねて "Create"
              CTA を提示します。
            </li>
            <li>
              <strong>Search no result</strong> — 検索結果が 0 件のときに、"Clear filters"
              や「再検索」を促します。
            </li>
            <li>
              <strong>Error / unauthorized</strong> — 接続失敗や権限不足のときに、retry や contact
              の CTA を提示します。
            </li>
          </ul>
        </DocSection>
      }
      accessibility={[
        <>
          icon には <code>aria-hidden="true"</code> を付け、状態は title + description の text
          で伝えます。
        </>,
        <>
          title には <code>&lt;h3&gt;</code> などの heading を使用して document hierarchy
          を維持します。
        </>,
        'action は最大 2 button（primary + secondary）までに留めます。選択肢が多すぎると判断疲れを招きます。',
        '「何もない」状態では、user の現在の意図に沿った次の提案文を提示します。',
      ]}
      code={CODE}
    />
  )
}

function EmptyStateLivePreview() {
  const [size, setSize] = createSignal<EmptyStateSize>('m')
  const [showActions, setShowActions] = createSignal(true)
  const [icon, setIcon] = createSignal('📁')
  const [title, setTitle] = createSignal('No projects yet')
  const [description, setDescription] = createSignal(
    '最初の project を作って始めましょう。token / component / docs を一元管理できます。',
  )

  const binders = [
    bind({
      target: signalTarget('empty-state.size', size, (v) => setSize(v as EmptyStateSize)),
      control: select(['s', 'm', 'l'] as const),
      placement: { semantic: 'tool', group: 'empty-state', label: 'Size', order: 1 },
    }),
    bind({
      target: signalTarget('empty-state.actions', showActions, setShowActions),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'empty-state', label: 'Show actions', order: 2 },
    }),
    bind({
      target: signalTarget('empty-state.icon', icon, setIcon),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Icon', order: 1 },
    }),
    bind({
      target: signalTarget('empty-state.title', title, setTitle),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Title', order: 2 },
    }),
    bind({
      target: signalTarget('empty-state.description', description, setDescription),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Description', order: 3 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'empty-state-live-preview' })

  return (
    <EditorPlayground>
      <div ref={selectable} class="creo-empty-state" data-size={size()}>
        <div class="creo-empty-state-icon" aria-hidden="true">
          {icon()}
        </div>
        <h3 class="creo-empty-state-title">{title()}</h3>
        <p class="creo-empty-state-description">{description()}</p>
        <Show when={showActions()}>
          <div class="creo-empty-state-actions">
            <button type="button" class="creo-btn" data-variant="primary">
              Create project
            </button>
            <button type="button" class="creo-btn" data-variant="ghost">
              Read docs
            </button>
          </div>
        </Show>
      </div>
    </EditorPlayground>
  )
}
