import {
  bind,
  select,
  signalTarget,
  string,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { createSignal } from 'solid-js'
import { ComponentDoc, DocSection, EditorPlayground } from '../../ui/ComponentDoc'

const PROPS = [
  {
    attr: 'data-variant',
    values: 'default / marketing',
    def: 'default',
    meaning: 'default = product app header (slim)、 marketing = landing page header (大胆)',
  },
  {
    attr: 'data-sticky',
    values: '"true"',
    def: '—',
    meaning: 'scroll 中も top 固定、 navigation 常時可視',
  },
  {
    attr: 'data-elevation',
    values: 'none / default (shadow.s)',
    def: 'default',
    meaning: 'header 下端の shadow / border、 page との視覚分離',
  },
] as const

const TOKENS = [
  { slot: 'background', token: 'color.surface.surface' },
  { slot: 'border-bottom (default)', token: 'color.surface.border 1px' },
  { slot: 'shadow (default elevation)', token: 'shadow.s' },
  { slot: 'logo size', token: '24px (default) / 32px (marketing)' },
  { slot: 'padding (default)', token: 'spacing.s × spacing.m' },
  { slot: 'padding (marketing)', token: 'spacing.m × spacing.l' },
  { slot: 'gap (logo / nav / actions)', token: 'spacing.m' },
  { slot: 'sticky z-index', token: '50 (above page content、 below modals)' },
] as const

const CODE = `<header class="creo-header" data-sticky="true">
  <div class="creo-header-logo">
    <a href="/" aria-label="creo-ui、 home へ">✨ creo-ui</a>
  </div>
  <nav class="creo-header-nav" aria-label="primary">
    <a href="/docs">Docs</a>
    <a href="/components">Components</a>
    <a href="/blog">Blog</a>
  </nav>
  <div class="creo-header-actions">
    <button type="button" class="creo-btn" data-variant="ghost">Sign in</button>
    <button type="button" class="creo-btn" data-variant="primary">Sign up</button>
  </div>
</header>

<!-- Marketing variant -->
<header class="creo-header" data-variant="marketing">
  ...
</header>

<!-- Flat (no shadow / border) -->
<header class="creo-header" data-elevation="none">
  ...
</header>`

type HeaderVariant = 'default' | 'marketing'
type HeaderElevation = 'default' | 'none'

export default function Header() {
  return (
    <ComponentDoc
      title="Header"
      lead="page 上部の navigation bar — logo / nav / actions の 3-slot ViewBuilder。 default variant は product app 用 slim、 marketing variant は landing page 用 大胆 layout。 sticky で scroll 中も top 固定可能、 elevation で page との視覚分離。"
      playgroundHint="playground header の variant / elevation / logo / CTA label を即時編集できる。"
      preview={
        <>
          <HeaderLivePreview />
          <div class="docs-preview-row-label">Default (product app)</div>
          <header class="creo-header" style={{ position: 'static' }}>
            <div class="creo-header-logo">creo-ui</div>
            <nav class="creo-header-nav">
              <a href="#home">Home</a>
              <a href="#docs">Docs</a>
              <a href="#blog">Blog</a>
            </nav>
            <div class="creo-header-actions">
              <button type="button" class="creo-btn" data-variant="ghost" data-size="s">
                Sign in
              </button>
              <button type="button" class="creo-btn" data-variant="primary" data-size="s">
                Sign up
              </button>
            </div>
          </header>

          <div class="docs-preview-row-label">Marketing variant</div>
          <header class="creo-header" data-variant="marketing" style={{ position: 'static' }}>
            <div class="creo-header-logo">✨ creo-ui</div>
            <nav class="creo-header-nav">
              <a href="#features">Features</a>
              <a href="#pricing">Pricing</a>
              <a href="#docs">Docs</a>
              <a href="#blog">Blog</a>
            </nav>
            <div class="creo-header-actions">
              <button type="button" class="creo-btn" data-variant="ghost">
                Sign in
              </button>
              <button type="button" class="creo-btn" data-variant="primary">
                Get started
              </button>
            </div>
          </header>

          <div class="docs-preview-row-label">No elevation (flat)</div>
          <header class="creo-header" data-elevation="none" style={{ position: 'static' }}>
            <div class="creo-header-logo">Flat</div>
            <nav class="creo-header-nav">
              <a href="#a">Item</a>
            </nav>
            <div class="creo-header-actions">
              <button type="button" class="creo-btn" data-variant="primary" data-size="s">
                Action
              </button>
            </div>
          </header>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      beforeAccessibility={
        <DocSection title="3-slot 構造">
          <ul class="docs-bullet-list">
            <li>
              <strong>logo</strong> (left) — brand identity、 home に link
            </li>
            <li>
              <strong>nav</strong> (center) — primary navigation、 link 群 (3-7 項目)
            </li>
            <li>
              <strong>actions</strong> (right) — sign-in / cart / search / user menu 等の CTA
            </li>
            <li>mobile では nav が折り畳み (hamburger button → drawer / popover で展開)</li>
          </ul>
        </DocSection>
      }
      accessibility={[
        <>
          wrapper は <code>&lt;header&gt;</code> (page-level)、 nav 部分は{' '}
          <code>&lt;nav aria-label="primary"&gt;</code>
        </>,
        <>
          logo link は <code>aria-label</code> ("creo-ui、 home へ" 等)
        </>,
        'sticky 時 z-index 設計 (modal / drawer の下、 page content の上)',
        'nav 数 ≤ 7、 8+ なら "More" menu に折り畳み',
        'mobile breakpoint で nav → hamburger menu へ転換',
      ]}
      code={CODE}
    />
  )
}

function HeaderLivePreview() {
  const [variant, setVariant] = createSignal<HeaderVariant>('default')
  const [elevation, setElevation] = createSignal<HeaderElevation>('default')
  const [logo, setLogo] = createSignal('✨ creo-ui')
  const [ctaLabel, setCtaLabel] = createSignal('Sign up')

  const binders = [
    bind({
      target: signalTarget('header.variant', variant, (v) => setVariant(v as HeaderVariant)),
      control: select(['default', 'marketing'] as const),
      placement: { semantic: 'tool', group: 'header', label: 'Variant', order: 1 },
    }),
    bind({
      target: signalTarget('header.elevation', elevation, (v) =>
        setElevation(v as HeaderElevation),
      ),
      control: select(['default', 'none'] as const),
      placement: { semantic: 'tool', group: 'header', label: 'Elevation', order: 2 },
    }),
    bind({
      target: signalTarget('header.logo', logo, setLogo),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Logo', order: 1 },
    }),
    bind({
      target: signalTarget('header.cta', ctaLabel, setCtaLabel),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'CTA label', order: 2 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'header-live-preview' })

  return (
    <EditorPlayground>
      <header
        ref={selectable}
        class="creo-header"
        data-variant={variant() === 'marketing' ? 'marketing' : undefined}
        data-elevation={elevation() === 'none' ? 'none' : undefined}
        style={{ position: 'static', width: '100%' }}
      >
        <div class="creo-header-logo">{logo()}</div>
        <nav class="creo-header-nav">
          <a href="#home">Home</a>
          <a href="#docs">Docs</a>
          <a href="#blog">Blog</a>
        </nav>
        <div class="creo-header-actions">
          <button type="button" class="creo-btn" data-variant="ghost" data-size="s">
            Sign in
          </button>
          <button type="button" class="creo-btn" data-variant="primary" data-size="s">
            {ctaLabel()}
          </button>
        </div>
      </header>
    </EditorPlayground>
  )
}
