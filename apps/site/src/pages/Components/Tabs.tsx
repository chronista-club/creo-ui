import {
  CUPinnableTabBar,
  type CUPinnableTabItem,
  CUTab,
  CUTabList,
  CUTabPanel,
  CUTabs,
  type CUTabsOrientation,
  type CUTabsSize,
  type CUTabsVariant,
  createPinnableTabState,
} from '@chronista-club/creo-ui/controls'
import {
  bind,
  select,
  signalTarget,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { createSignal, For, Show } from 'solid-js'
import CodeBlock from '../../ui/CodeBlock'
import { ComponentDoc, EditorPlayground } from '../../ui/ComponentDoc'

const PROPS = [
  {
    attr: 'data-variant',
    values: 'underline (default) / pill',
    def: 'underline',
    meaning: '選択表現 — underline（選択線） / pill（ブランド塗りのカプセル）',
  },
  {
    attr: 'data-size',
    values: 's / m / l',
    def: 'm',
    meaning: '5-tier 尺度の中央 m が標準。高密度ツールバーは s、主要見出し下は l',
  },
  {
    attr: 'data-orientation',
    values: 'horizontal (default) / vertical',
    def: 'horizontal',
    meaning: 'タブ並びの軸。vertical では左サイドの縦タブ＋右パネルの 2 カラム構成になります',
  },
  {
    attr: 'mountMode (Solid)',
    values: 'keep-mounted / lazy / unmount',
    def: 'keep-mounted',
    meaning:
      '非表示パネルの DOM 保持戦略（入力保持 / 初回表示で遅延マウント / 非表示時アンマウント）',
  },
  {
    attr: 'CUPinnableTabBar',
    values: 'data-pinned="true|false" / data-active="true"',
    def: '—',
    meaning:
      'Swift 版と同型の「ピン留め × N ＋ 未ピン追従プレビュー × 1 ＋ 閉じる」ワークスペースタブバー',
  },
] as const

const TOKENS = [
  { slot: 'tab text (inactive)', token: 'color.text.secondary' },
  { slot: 'tab text (active / underline)', token: '--text-brand-readable' },
  { slot: 'underline / pill fill (active)', token: '--fill-brand + --on-fill-brand' },
  { slot: 'pill list track', token: '--surface-veil-1 + radius.m' },
  { slot: 'pinnable bar strip', token: 'color.surface.bg-subtle + color.surface.border (直角)' },
  {
    slot: 'pinnable chip (active / preview)',
    token: 'color.surface.surface + color.brand.primary + radius.s',
  },
  { slot: 'padding & min-height', token: 'spacing.{xs/s/m/l} × layout.target.{hit/focus/tap}' },
  { slot: 'transition', token: 'motion.mapping.toggle.{duration,easing}' },
] as const

const SOLID_CODE = `import {
  CUTabs,
  CUTabList,
  CUTab,
  CUTabPanel,
  CUPinnableTabBar,
  createPinnableTabState,
} from '@chronista-club/creo-ui/controls'

// 1) Compound API — WAI-ARIA ID 自動結線・矢印/Home/End キー操作・パネル DOM 保持
<CUTabs defaultValue="overview" variant="underline" mountMode="keep-mounted">
  <CUTabList aria-label="設定セクション">
    <CUTab value="overview">Overview</CUTab>
    <CUTab value="tokens" badge={<span class="creo-badge" data-variant="brand">12</span>}>
      Tokens
    </CUTab>
    <CUTab value="audit" disabled>Audit</CUTab>
  </CUTabList>
  <CUTabPanel value="overview">...</CUTabPanel>
  <CUTabPanel value="tokens" mountMode="lazy">...</CUTabPanel>
</CUTabs>

// 2) items 簡略記法 + 縦タブ (orientation="vertical")
<CUTabs
  orientation="vertical"
  variant="pill"
  size="s"
  items={[
    { value: 'general', label: '一般', content: () => <GeneralPane /> },
    { value: 'shortcuts', label: 'キーバインド', mountMode: 'lazy', content: () => <KeymapPane /> },
  ]}
/>

// 3) ワークスペース用ピン留めタブバー（Swift CUPinnableTabBar / State と同一不変条件）
const tabs = createPinnableTabState({
  pinnedIDs: ['tokens.kdl', 'tabs.css'],
  previewID: 'README.md',
  activeID: 'README.md',
})

<CUPinnableTabBar
  listAriaLabel="開いているファイル"
  items={tabs.orderedIDs().map((id) => ({
    id,
    title: id,
    isPinned: tabs.isPinned(id),
  }))}
  activeID={tabs.activeID()}
  onSelect={tabs.focus}
  onTogglePin={tabs.togglePin}
  onPin={tabs.pin}
  onClose={tabs.close}
/>`

const CODE = `<!-- CSS class 単体で利用する場合 (Tier 2 / 静的 HTML) -->
<div class="creo-tabs">
  <div class="creo-tabs-list" role="tablist">
    <button type="button" class="creo-tabs-tab" role="tab"
            aria-selected="true" aria-controls="p1" id="t1">
      Overview
    </button>
    <button type="button" class="creo-tabs-tab" role="tab"
            aria-selected="false" aria-controls="p2" id="t2">
      Settings
    </button>
  </div>
  <div class="creo-tabs-panel" id="p1" role="tabpanel" aria-labelledby="t1">
    ...
  </div>
</div>

<!-- Pill variant / Vertical orientation -->
<div class="creo-tabs" data-variant="pill" data-size="s">...</div>
<div class="creo-tabs" data-orientation="vertical">...</div>`

type TabsSelected = 'overview' | 'foundations' | 'controls'

const WORKSPACE_FILES: ReadonlyArray<{
  id: string
  title: string
  subtitle: string
  summary: string
}> = [
  {
    id: 'creo.kdl',
    title: 'creo.kdl',
    subtitle: 'protocol',
    summary: '5 色パレット c1..c5 と roles から Light / Dark 52 スロットを導出するテーマ定義です。',
  },
  {
    id: 'CUTabs.tsx',
    title: 'CUTabs.tsx',
    subtitle: 'controls',
    summary: 'WAI-ARIA 自動結線・roving tabindex・3 種のパネル保持戦略を備えたビュー切替タブです。',
  },
  {
    id: 'CUPinnableTabBar.tsx',
    title: 'CUPinnableTabBar.tsx',
    subtitle: 'controls',
    summary: 'ピン留め × N ＋ 未ピン追従プレビュー × 1 の状態不変条件を Swift と共有します。',
  },
  {
    id: 'tokens.css',
    title: 'tokens.css',
    subtitle: 'dist',
    summary: 'Chrome の単一 :root 閾値を避けてカテゴリ分割された CSS カスタムプロパティ出力です。',
  },
  {
    id: 'InspectorPane.rs',
    title: 'InspectorPane.rs',
    subtitle: 'inspector',
    summary: 'GPUI 製インスペクタと物理コントローラ（ROTO / LPD8）を結ぶ共通ペインです。',
  },
]

export default function Tabs() {
  return (
    <ComponentDoc
      title="Tabs"
      lead={
        <>
          同一コンテキスト内で複数のビューや作業対象を切り替えるナビゲーションです。CreoUI
          では用途に応じて{' '}
          <strong>
            1. ビュー切替用の <code>&lt;CUTabs&gt;</code>
          </strong>
          （<code>underline</code> / <code>pill</code> × 横・縦軸 × パネル DOM 保持戦略）と、
          <strong>
            2. ワークスペース用の <code>&lt;CUPinnableTabBar&gt;</code>
          </strong>
          （ピン留め × N ＋ 未ピン追従プレビュー × 1 ＋ 閉じる、Swift 版と同型）の 2 系統を{' '}
          <code>@chronista-club/creo-ui/controls</code> から提供します。
        </>
      }
      playgroundHint="playground tabs の variant / size / orientation / selected tab を即時編集できます。矢印キー・Home・End でも移動できます。"
      preview={
        <>
          <TabsLivePreview />

          <div class="docs-preview-row-label">
            Default (underline) + Badge + Disabled + Form state 保持
          </div>
          <CUTabs defaultValue="general" mountMode="keep-mounted">
            <CUTabList aria-label="プロジェクト設定">
              <CUTab value="general">General</CUTab>
              <CUTab
                value="themes"
                badge={
                  <span class="creo-badge" data-variant="brand">
                    12
                  </span>
                }
              >
                Themes
              </CUTab>
              <CUTab value="enterprise" disabled>
                Enterprise (Locked)
              </CUTab>
            </CUTabList>
            <CUTabPanel value="general">
              <div class="cu-col cu-gap-xs">
                <span>
                  <code>mountMode="keep-mounted"</code>
                  （既定）のため、下の欄に入力してから別タブへ往復しても入力値とフォーカス履歴がそのまま残ります。
                </span>
                <input
                  class="creo-input"
                  type="text"
                  defaultValue="下書きのテキストを編集して Themes タブと往復してみてください"
                />
              </div>
            </CUTabPanel>
            <CUTabPanel value="themes">
              6 ファミリー × Light / Dark = 12 テーマの DTCG
              トークンがリアルタイムに切り替わります。
            </CUTabPanel>
            <CUTabPanel value="enterprise">ロック中のパネルです。</CUTabPanel>
          </CUTabs>

          <div class="docs-preview-row-label">Pill variant × Sizes (s / m / l)</div>
          <div class="cu-col cu-gap-m">
            <CUTabs
              variant="pill"
              size="s"
              defaultValue="day"
              listAriaLabel="期間切替 (s)"
              items={[
                { value: 'day', label: 'Day (s)' },
                { value: 'week', label: 'Week' },
                { value: 'month', label: 'Month' },
              ]}
            />
            <CUTabs
              variant="pill"
              size="l"
              defaultValue="design"
              listAriaLabel="モード切替 (l)"
              items={[
                { value: 'design', label: 'Design Surface (l)' },
                { value: 'inspect', label: 'Live Inspector' },
              ]}
            />
          </div>

          <div class="docs-preview-row-label">Vertical orientation (設定サイドタブ)</div>
          <CUTabs
            orientation="vertical"
            defaultValue="appearance"
            listAriaLabel="環境設定カテゴリ"
            items={[
              {
                value: 'appearance',
                label: '外観・テーマ',
                content: (
                  <article class="creo-card" data-padding="m">
                    <strong>外観・テーマ</strong>
                    <p style={{ margin: '0.5rem 0 0' }}>
                      縦並び時は <code>ArrowUp</code> / <code>ArrowDown</code>{' '}
                      でタブ間を移動し、右辺にブランド色の選択バーが表示されます。
                    </p>
                  </article>
                ),
              },
              {
                value: 'keybindings',
                label: 'キーバインド',
                content: (
                  <article class="creo-card" data-padding="m">
                    <strong>キーバインド</strong>
                    <p style={{ margin: '0.5rem 0 0' }}>
                      <code>Home</code> / <code>End</code> で先頭・末尾の有効タブへジャンプします。
                    </p>
                  </article>
                ),
              },
              {
                value: 'devices',
                label: '接続機材 (LNX)',
                content: (
                  <article class="creo-card" data-padding="m">
                    <strong>接続機材 (LNX)</strong>
                    <p style={{ margin: '0.5rem 0 0' }}>
                      ROTO-CONTROL / AKAI LPD8 のバンク割り当てを確認できます。
                    </p>
                  </article>
                ),
              },
            ]}
          />
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      beforeAccessibility={
        <section>
          <h2 class="docs-section-title">
            SolidJS API — <code>&lt;CUTabs&gt;</code> &amp; <code>&lt;CUPinnableTabBar&gt;</code>
          </h2>
          <p class="docs-page-lead">
            <code>@chronista-club/creo-ui/controls</code> は用途の異なる 2
            つのタブプリミティブを提供します。設定画面やカード内のビュー切替には{' '}
            <code>&lt;CUTabs&gt;</code>
            、エディタ・インスペクタ・マルチペインで「一覧からクリックした項目を 1
            枠のプレビューで追いかけ、残したいものだけピン留めする」体験には Swift 版{' '}
            <code>CUPinnableTabBar</code> と同じ状態機械を持つ <code>&lt;CUPinnableTabBar&gt;</code>{' '}
            ＋ <code>createPinnableTabState</code> を使います。
          </p>
          <div class="docs-component-preview">
            <div class="docs-preview-row-label">
              Interactive Workspace Demo — CUPinnableTabBar（クリックでプレビュー置換 ／
              ダブルクリックまたはピンアイコンで固定 ／ ×・中クリックで閉じる）
            </div>
            <PinnableTabsInteractiveDemo />
          </div>
          <CodeBlock code={SOLID_CODE} />
        </section>
      }
      accessibility={[
        <>
          <code>&lt;CUTabs&gt;</code> は一意な ID を自動採番し、<code>role="tab"</code> の{' '}
          <code>aria-controls</code> と <code>role="tabpanel"</code> の <code>aria-labelledby</code>{' '}
          を自動で結線します（空白やスラッシュを含む <code>value</code> でも安全な HTML ID
          トークンへ正規化されます）。
        </>,
        <>
          roving <code>tabindex</code> により Tab キーでは選択中タブ 1
          つだけにフォーカスが当たり、横並びでは <code>ArrowLeft</code> / <code>ArrowRight</code>
          、縦並びでは <code>ArrowUp</code> / <code>ArrowDown</code>（および <code>Home</code> /{' '}
          <code>End</code>）で非活性タブをスキップしながら循環移動します。
        </>,
        <>
          重い通信を伴うタブでは <code>activationMode="manual"</code>{' '}
          を指定すると、矢印キーではフォーカス移動のみを行い <code>Enter</code> / <code>Space</code>{' '}
          で選択を確定できます。
        </>,
        <>
          <code>&lt;CUPinnableTabBar&gt;</code> は「タブ選択」「ピン留め切替」「閉じる」を
          <strong>
            兄弟の <code>&lt;button&gt;</code>
          </strong>{' '}
          として並べるため、HTML
          規約違反となるボタンの入れ子を作らずスクリーンリーダーとキーボードから個別に操作できます。
        </>,
      ]}
      code={CODE}
    />
  )
}

function TabsLivePreview() {
  const [variant, setVariant] = createSignal<CUTabsVariant>('underline')
  const [size, setSize] = createSignal<CUTabsSize>('m')
  const [orientation, setOrientation] = createSignal<CUTabsOrientation>('horizontal')
  const [selected, setSelected] = createSignal<TabsSelected>('overview')

  const binders = [
    bind({
      target: signalTarget('tabs.variant', variant, (v) => setVariant(v as CUTabsVariant)),
      control: select(['underline', 'pill'] as const),
      placement: { semantic: 'tool', group: 'tabs', label: 'Variant', order: 1 },
    }),
    bind({
      target: signalTarget('tabs.size', size, (v) => setSize(v as CUTabsSize)),
      control: select(['s', 'm', 'l'] as const),
      placement: { semantic: 'tool', group: 'tabs', label: 'Size', order: 2 },
    }),
    bind({
      target: signalTarget('tabs.orientation', orientation, (v) =>
        setOrientation(v as CUTabsOrientation),
      ),
      control: select(['horizontal', 'vertical'] as const),
      placement: { semantic: 'tool', group: 'tabs', label: 'Orientation', order: 3 },
    }),
    bind({
      target: signalTarget('tabs.selected', selected, (v) => setSelected(v as TabsSelected)),
      control: select(['overview', 'foundations', 'controls'] as const),
      placement: { semantic: 'tool', group: 'tabs', label: 'Selected', order: 4 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'tabs-live-preview' })

  return (
    <EditorPlayground>
      <CUTabs
        ref={selectable}
        variant={variant()}
        size={size()}
        orientation={orientation()}
        value={selected()}
        onValueChange={(v) => setSelected(v as TabsSelected)}
        listAriaLabel="Playground tabs"
        items={[
          {
            value: 'overview',
            label: 'Overview',
            content: 'Overview — 単一 DTCG トークンから Web / Swift / Rust へ展開します。',
          },
          {
            value: 'foundations',
            label: 'Foundations',
            content: 'Foundations — 5-tier 尺度と 12 テーマの視覚定数を共有します。',
          },
          {
            value: 'controls',
            label: 'Controls',
            content: 'Controls — WAI-ARIA・キーボード操作・状態機械を内包した Solid 2 部品群です。',
          },
        ]}
      />
    </EditorPlayground>
  )
}

function PinnableTabsInteractiveDemo() {
  const tabs = createPinnableTabState<string>({
    pinnedIDs: ['creo.kdl', 'CUTabs.tsx'],
    previewID: 'CUPinnableTabBar.tsx',
    activeID: 'CUPinnableTabBar.tsx',
  })

  const fileMap = new Map(WORKSPACE_FILES.map((f) => [f.id, f]))

  const items = (): CUPinnableTabItem<string>[] =>
    tabs.orderedIDs().map((id) => {
      const meta = fileMap.get(id)
      return {
        id,
        title: meta?.title ?? id,
        subtitle: meta?.subtitle,
        isPinned: tabs.isPinned(id),
      }
    })

  const activeMeta = () => {
    const id = tabs.activeID()
    return id ? fileMap.get(id) : undefined
  }

  return (
    <div class="cu-col cu-gap-s" style={{ width: '100%' }}>
      <div class="cu-row cu-gap-xs cu-center" style={{ 'flex-wrap': 'wrap' }}>
        <span
          style={{ 'font-size': 'var(--typography-size-xs)', color: 'var(--color-text-tertiary)' }}
        >
          ツリーから開く（未ピンは破線プレビュー枠 1 つを置換）:
        </span>
        <For each={WORKSPACE_FILES}>
          {(file) => (
            <button
              type="button"
              class="creo-btn"
              data-variant={tabs.activeID() === file.id ? 'secondary' : 'ghost'}
              data-size="s"
              onClick={() => tabs.focus(file.id)}
              onDblClick={() => tabs.pin(file.id)}
            >
              {file.title}
            </button>
          )}
        </For>
      </div>

      <article class="creo-card" data-padding="none" style={{ overflow: 'hidden' }}>
        <CUPinnableTabBar
          listAriaLabel="ワークスペースタブ"
          items={items()}
          activeID={tabs.activeID()}
          onSelect={tabs.focus}
          onTogglePin={tabs.togglePin}
          onPin={tabs.pin}
          onClose={tabs.close}
        />
        <div style={{ padding: 'var(--spacing-m)' }}>
          <Show
            when={activeMeta()}
            fallback={
              <span style={{ color: 'var(--color-text-tertiary)' }}>
                開いているタブはありません。上のファイルボタンを押すとプレビュー枠で開きます。
              </span>
            }
          >
            {(meta) => (
              <div class="cu-col cu-gap-xs">
                <div class="cu-row cu-gap-xs cu-center">
                  <strong>{meta().title}</strong>
                  <span
                    class="creo-badge"
                    data-variant={tabs.isPinned(meta().id) ? 'brand' : 'neutral'}
                  >
                    {tabs.isPinned(meta().id) ? 'Pinned' : 'Preview (未ピン)'}
                  </span>
                </div>
                <p style={{ margin: 0, color: 'var(--color-text-secondary)' }}>{meta().summary}</p>
              </div>
            )}
          </Show>
        </div>
      </article>
    </div>
  )
}
