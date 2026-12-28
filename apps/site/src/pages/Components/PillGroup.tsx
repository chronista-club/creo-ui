import {
  CUPillGroup,
  type CUPillGroupLabelDisplay,
  type CUPillGroupSize,
  type CUPillGroupTone,
  type CUPillRailSpec,
} from '@chronista-club/creo-ui/controls'
import {
  bind,
  boolean,
  select,
  signalTarget,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { CreoIcon, SHARED } from '@chronista-club/creo-ui-icons'
import { createSignal } from 'solid-js'
import CodeBlock from '../../ui/CodeBlock'
import { ComponentDoc, DocSection, EditorPlayground } from '../../ui/ComponentDoc'

const PROPS = [
  {
    attr: 'data-tone',
    values: 'brand (default) / surface',
    def: 'brand',
    meaning:
      '滑走背景ピルのトーン（brand: ブランド塗り＋微光彩 / surface: 浮き上がるサーフェスカード）',
  },
  {
    attr: 'data-label-display',
    values: 'active (default) / always',
    def: 'active',
    meaning:
      'active は選択項目のみラベルを展開し、アイコン付き非選択項目はアイコン＋ツールチップに折りたたむ',
  },
  {
    attr: 'data-size',
    values: 's / m / l',
    def: 'm',
    meaning: 'レール高 28px / 32px / 38px（m = CUEdgeShell upEdge の標準 HUD 寸法）',
  },
  {
    attr: 'groups / items (Solid)',
    values: 'CUPillRailSpec[] / CUPillItemSpec[]',
    def: '—',
    meaning:
      '複数レール（groups）をまたいで単一ピルが横断滑走。1 レール単体（items）および Compound 子要素にも対応',
  },
  {
    attr: 'allowDeselect (Solid)',
    values: 'boolean',
    def: 'false',
    meaning: 'true のとき選択中の項目を再クリックすると value=null（ピル消灯）へ戻る',
  },
  {
    attr: '--_pill-group__cursor-beats',
    values: 'number (beats)',
    def: '3',
    meaning:
      '矢印キー操作時の一時フォーカスカーソル枠が消えるまでの拍数（--rhythm-tempo-bpm 基準・creo-ui-rhythm 依存ゼロ）',
  },
] as const

const TOKENS = [
  {
    slot: 'rail bg / border',
    token: 'color.surface.bg-subtle + color.surface.border + radius.full',
  },
  { slot: 'gliding pill (brand)', token: '--fill-brand + --on-fill-brand' },
  {
    slot: 'gliding pill (surface)',
    token: 'color.surface.surface + --text-brand-readable + elevation.1',
  },
  {
    slot: 'inactive item text',
    token: 'color.text.secondary (hover: color.text.primary)',
  },
  {
    slot: 'temporary cursor decay',
    token: 'rhythm.tempo.bpm (--rhythm-tempo-bpm = 82.7 → 3拍 ≈ 2.18s)',
  },
] as const

const CODE = `import { CUPillGroup, CUPillRail, CUPillItem } from '@chronista-club/creo-ui/controls'
import { CreoIcon, SHARED } from '@chronista-club/creo-ui-icons'

// 1) 複数レール横断滑走 (CUEdgeShell upEdge 等のトップバーナビゲーション)
<CUPillGroup
  aria-label="Workspace Navigation"
  value={scene()}
  onValueChange={setScene}
  allowDeselect
  groups={[
    {
      id: 'flow',
      ariaLabel: 'Scene Flow',
      items: [
        { value: 'atlas', label: 'Atlas', icon: <CreoIcon name={SHARED.globe} size={14} /> },
        { value: 'stream', label: 'Stream', icon: <CreoIcon name={SHARED.tray} size={14} /> },
        { value: 'memory', label: 'Memory', icon: <CreoIcon name={SHARED.file} size={14} /> },
      ],
    },
    {
      id: 'views',
      ariaLabel: 'Scene Views',
      subtle: true,
      items: [
        { value: 'threads', label: 'Threads', icon: <CreoIcon name={SHARED.treeStructure} size={14} /> },
        { value: 'settings', label: 'Settings', icon: <CreoIcon name={SHARED.gear} size={14} /> },
      ],
    },
  ]}
/>

// 2) 単一レール構成 (items または Compound API)
<CUPillGroup defaultValue="board" tone="surface" labelDisplay="always">
  <CUPillRail aria-label="View Mode">
    <CUPillItem value="board">Board</CUPillItem>
    <CUPillItem value="graph">Graph</CUPillItem>
  </CUPillRail>
</CUPillGroup>`

const NATIVE_CODE = `// Apple SwiftUI (CreoUI)
CUPillGroup(
    rails: [
        CUPillGroupRail(id: "flow", items: [
            CUPillItem(id: "atlas", title: "Atlas", icon: .globe),
            CUPillItem(id: "memory", title: "Memory", icon: .file),
        ]),
        CUPillGroupRail(id: "views", isSubtle: true, items: [
            CUPillItem(id: "settings", title: "Settings", icon: .gear),
        ]),
    ],
    activeID: activeScene,
    tone: .brand,
    labelDisplay: .activeOnly,
    allowsDeselection: true,
    onSelect: { activeScene = $0 }
)

// Rust GPUI 0.3 (creo-ui-gpui)
CreoPillGroup::from_rails(
    "hud-pills",
    [
        CreoPillRail::new("flow", [
            CreoPillItem::new("atlas", "Atlas").icon(CreoIconName::Globe),
            CreoPillItem::new("memory", "Memory").icon(CreoIconName::File),
        ]),
        CreoPillRail::new("views", [
            CreoPillItem::new("settings", "Settings").icon(CreoIconName::Gear),
        ]).subtle(true),
    ],
    active_scene.clone(),
)
.allow_deselect(true)
.on_select(|next, _win, cx| { ... })`

const MULTI_RAILS: readonly CUPillRailSpec[] = [
  {
    id: 'flow',
    ariaLabel: 'Scene Flow',
    items: [
      { value: 'atlas', label: 'Atlas', icon: <CreoIcon name={SHARED.globe} size={14} /> },
      { value: 'stream', label: 'Stream', icon: <CreoIcon name={SHARED.tray} size={14} /> },
      { value: 'memory', label: 'Memory', icon: <CreoIcon name={SHARED.file} size={14} /> },
      { value: 'sparkles', label: 'Compose', icon: <CreoIcon name={SHARED.sparkles} size={14} /> },
    ],
  },
  {
    id: 'views',
    ariaLabel: 'Scene Views',
    subtle: true,
    items: [
      {
        value: 'threads',
        label: 'Threads',
        icon: <CreoIcon name={SHARED.treeStructure} size={14} />,
      },
      { value: 'sliders', label: 'Tune', icon: <CreoIcon name={SHARED.sliders} size={14} /> },
      { value: 'settings', label: 'Settings', icon: <CreoIcon name={SHARED.gear} size={14} /> },
    ],
  },
]

export default function PillGroup() {
  const [singleVal, setSingleVal] = createSignal<string | null>('board')

  return (
    <ComponentDoc
      title="Pill group"
      lead={
        <>
          単一の背景ピルが複数カプセルレール間も横断して滑走（Synchro Glide: 280ms + 42%
          時点での文字色反転）するボタングループです。
          <code>CUEdgeShell</code> の <code>upEdge</code>{' '}
          ナビゲーションやコンパクトなビュー切替に適しており、矢印キー移動時は共通 DTCG トークン
          <code>--rhythm-tempo-bpm</code> に連動した一時フォーカスカーソル枠が 3 拍（約
          2.18s）で自然に溶けて消えます。
        </>
      }
      playgroundHint="tone / size / labelDisplay / allowDeselect をライブ編集し、クリックや ← / → キーで滑走と 3 拍一時カーソル枠を確認できます。"
      preview={
        <>
          <PillGroupLivePreview />

          <div class="docs-preview-row-label">Single-Rail (Surface Tone · Always Labels)</div>
          <CUPillGroup
            aria-label="View Switcher"
            value={singleVal()}
            onValueChange={setSingleVal}
            tone="surface"
            labelDisplay="always"
            items={[
              { value: 'board', label: 'Board', icon: <CreoIcon name={SHARED.tray} size={14} /> },
              { value: 'graph', label: 'Graph', icon: <CreoIcon name={SHARED.globe} size={14} /> },
              {
                value: 'threads',
                label: 'Threads',
                icon: <CreoIcon name={SHARED.treeStructure} size={14} />,
              },
            ]}
          />
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      beforeAccessibility={
        <DocSection title="SwiftUI & Rust GPUI Parity">
          <p>
            Web（<code>CUPillGroup</code>）・Apple SwiftUI（<code>CUPillGroup</code>）・Rust GPUI（
            <code>CreoPillGroup</code>）の 3 プラットフォームすべてで同一のデータモデル（単一{' '}
            <code>items</code> / 複数 <code>rails</code>・<code>null / nil / None</code> 解除・3
            拍一時フォーカスカーソル）を提供しています。
          </p>
          <CodeBlock code={NATIVE_CODE} />
        </DocSection>
      }
      accessibility={[
        <>
          ルート要素は <code>&lt;nav&gt;</code>、各カプセルレールはセマンティック{' '}
          <code>&lt;fieldset&gt;</code> で構成し、レールごとに <code>aria-label</code>{' '}
          を付与します。
        </>,
        <>
          選択項目は <code>aria-pressed="true"</code> と roving <code>tabindex="0"</code> を持ち、
          <code>ArrowLeft / ArrowRight / ArrowUp / ArrowDown / Home / End</code>{' '}
          で複数レールを横断移動（<code>disabled</code> 項目は自動スキップ）できます。
        </>,
        <>
          キーボード移動時は共通 DTCG トークン <code>--rhythm-tempo-bpm</code>{' '}
          に基づく一時フォーカスカーソル枠が 3 拍（約 2.18s）で自然減衰し、
          <code>prefers-reduced-motion: reduce</code>{' '}
          有効時はピル滑走・インク反転とも遅延ゼロで即時反映されます。
        </>,
      ]}
      code={CODE}
    />
  )
}

function PillGroupLivePreview() {
  const [tone, setTone] = createSignal<CUPillGroupTone>('brand')
  const [size, setSize] = createSignal<CUPillGroupSize>('m')
  const [labelDisplay, setLabelDisplay] = createSignal<CUPillGroupLabelDisplay>('active')
  const [allowDeselect, setAllowDeselect] = createSignal(true)
  const [selected, setSelected] = createSignal<string | null>('stream')

  const binders = [
    bind({
      target: signalTarget('pillGroup.tone', tone, (v) => setTone(v as CUPillGroupTone)),
      control: select(['brand', 'surface'] as const),
      placement: { semantic: 'tool', group: 'pill-group', label: 'Tone', order: 1 },
    }),
    bind({
      target: signalTarget('pillGroup.size', size, (v) => setSize(v as CUPillGroupSize)),
      control: select(['s', 'm', 'l'] as const),
      placement: { semantic: 'tool', group: 'pill-group', label: 'Size', order: 2 },
    }),
    bind({
      target: signalTarget('pillGroup.labelDisplay', labelDisplay, (v) =>
        setLabelDisplay(v as CUPillGroupLabelDisplay),
      ),
      control: select(['active', 'always'] as const),
      placement: { semantic: 'tool', group: 'pill-group', label: 'Label display', order: 3 },
    }),
    bind({
      target: signalTarget('pillGroup.allowDeselect', allowDeselect, setAllowDeselect),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'pill-group', label: 'Allow deselect', order: 4 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'pill-group-live-preview' })

  return (
    <EditorPlayground>
      <div ref={selectable}>
        <CUPillGroup
          aria-label="Workspace Navigation"
          groups={MULTI_RAILS}
          value={selected()}
          onValueChange={setSelected}
          tone={tone()}
          size={size()}
          labelDisplay={labelDisplay()}
          allowDeselect={allowDeselect()}
        />
      </div>
    </EditorPlayground>
  )
}
