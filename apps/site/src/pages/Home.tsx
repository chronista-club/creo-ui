import { defaultPersona } from '@chronista-club/creo-character'
import { CreoCharacterSvg } from '@chronista-club/creo-character/solid'
import { CUButton } from '@chronista-club/creo-ui/controls'
import { CreoIcon, SHARED } from '@chronista-club/creo-ui-icons'
import { PresenceStage } from '@chronista-club/creo-ui-rhythm/solid'
import { createSignal, For } from 'solid-js'
import { A } from '../ui/RouterLink'

type InstallTab = 'web' | 'motion' | 'swift' | 'rust'

const INSTALL_SNIPPETS: Record<InstallTab, { label: string; code: string }> = {
  web: {
    label: 'Web',
    code: `bun add @chronista-club/creo-ui solid-js
bun add @chronista-club/creo-ui-editor-host   # Headless Editor Mode
bun add @chronista-club/creo-ui-icons     # Iconify + 共有 70 アイコン`,
  },
  motion: {
    label: 'Shell / Rhythm / Character',
    code: `bun add @chronista-club/creo-ui-layout        # 2D Pane Engine + PaneStage
bun add @chronista-club/creo-ui-frame         # 3D Frame / FLIP / Spring / Timeline
bun add @chronista-club/creo-ui-rhythm        # 共通拍動 / PresenceStage
bun add @chronista-club/creo-character        # CreoPersona v1 (SVG / Three / Solid)`,
  },
  swift: {
    label: 'Apple (SPM)',
    code: `// Package.swift
.package(url: "https://github.com/chronista-club/creo-ui", branch: "main")`,
  },
  rust: {
    label: 'Rust',
    code: `# Cargo.toml
creo-ui = "0.13.0"            # zero-dep tokens + 12 CreoTheme
# opt-in: features = ["kdl"]  # KDL theme parser`,
  },
}

type FeatureKind = 'theme' | 'shells' | 'rhythm' | 'character' | 'editor'

interface FeatureHighlight {
  kind: FeatureKind
  title: string
  body: string
  href: string
  cta: string
}

const FEATURES: readonly FeatureHighlight[] = [
  {
    kind: 'theme',
    title: '5 色パレット（KDL）と 12 テーマ',
    body: 'protocol/themes/*.kdl の 5 色パレットと roles を単一ソースに、Web / Swift / Rust / GPUI へ 12 テーマを自動生成します。',
    href: '/foundations/theming',
    cta: 'Theming →',
  },
  {
    kind: 'shells',
    title: '画面の枠組み（Shells）',
    body: 'このサイト自体も CUEdgeShell・CURail・CUPageShell 上で動いています。上下左右の帯と本文領域を揃えて組めます。',
    href: '/packages/shells',
    cta: 'App Layout →',
  },
  {
    kind: 'rhythm',
    title: '共通の拍動とモーション（Rhythm & Frame）',
    body: '単一 RAF 時計の拍動（PresenceStage）と 3D Frame / FLIP / spring で、静かさと連続性を両立します。',
    href: '/packages/rhythm',
    cta: 'Rhythm & Presence →',
  },
  {
    kind: 'character',
    title: 'キャラクター（Creo Character）',
    body: 'CreoPersona v1 から SVG / Three.js / Solid エディタまで、共通人格のキャラクターを再現できます。',
    href: '/packages/character',
    cta: 'Character →',
  },
  {
    kind: 'editor',
    title: 'ライブ編集（Editor Mode & Inspector）',
    body: 'Content 非侵襲の Headless オーバーレイと Editor Link により、稼働中の surface を外部 Inspector からライブ編集できます。',
    href: '/concepts/editor-mode',
    cta: 'Editor Mode →',
  },
]

const THEME_PREVIEW_ROWS: readonly (readonly string[])[] = [
  [
    'oklch(0.78 0.13 140)',
    'oklch(0.75 0.12 160)',
    'oklch(0.75 0.11 195)',
    'oklch(0.72 0.11 250)',
    'oklch(0.7 0.12 300)',
  ],
  [
    'oklch(0.851 0.112 155.1)',
    'oklch(0.918 0.104 172.7)',
    'oklch(0.958 0.054 196.3)',
    'oklch(0.943 0.086 149.8)',
    'oklch(0.98 0.073 107.7)',
  ],
  [
    'oklch(0.505 0.15 270.7)',
    'oklch(0.27 0.149 270.6)',
    'oklch(0.726 0.205 333.7)',
    'oklch(0.648 0.271 346.5)',
    'oklch(0.88 0.102 200.1)',
  ],
  [
    'oklch(0.658 0.119 218.5)',
    'oklch(0.732 0.14 111.3)',
    'oklch(0.98 0.099 109.9)',
    'oklch(0.393 0.106 141.7)',
    'oklch(0.706 0.187 47.2)',
  ],
  [
    'oklch(0.377 0.036 233.8)',
    'oklch(0.635 0.076 183.1)',
    'oklch(0.833 0.106 90.9)',
    'oklch(0.775 0.109 62.8)',
    'oklch(0.67 0.129 39.1)',
  ],
  [
    'oklch(0.482 0.092 308.4)',
    'oklch(0.263 0.098 311.9)',
    'oklch(0.684 0.192 351.5)',
    'oklch(0.603 0.24 6.4)',
    'oklch(0.768 0.028 208.3)',
  ],
]

function FeatureVisual(props: { kind: FeatureKind }) {
  if (props.kind === 'theme') {
    return (
      <div class="docs-fv docs-fv--theme" aria-hidden="true">
        <For each={THEME_PREVIEW_ROWS}>
          {(row) => (
            <div class="docs-fv-palette-row">
              <For each={row}>{(c) => <span style={{ background: c }} />}</For>
            </div>
          )}
        </For>
      </div>
    )
  }

  if (props.kind === 'shells') {
    return (
      <div class="docs-fv docs-fv--shells" aria-hidden="true">
        <div class="docs-fv-shell-top">
          <span class="docs-fv-shell-dot" />
          <span class="docs-fv-shell-bar" />
        </div>
        <div class="docs-fv-shell-body">
          <div class="docs-fv-shell-rail">
            <span class="is-on" />
            <span />
            <span />
          </div>
          <div class="docs-fv-shell-main">
            <span class="docs-fv-shell-line is-wide" />
            <span class="docs-fv-shell-line" />
            <div class="docs-fv-shell-cards">
              <span />
              <span />
            </div>
          </div>
        </div>
      </div>
    )
  }

  if (props.kind === 'rhythm') {
    return (
      <div class="docs-fv docs-fv--rhythm" aria-hidden="true">
        <span class="docs-fv-ring docs-fv-ring--outer" />
        <span class="docs-fv-ring docs-fv-ring--mid" />
        <span class="docs-fv-ring docs-fv-ring--core" />
        <svg class="docs-fv-wave" viewBox="0 0 120 36" fill="none">
          <title>Motion spring wave</title>
          <path
            d="M4 26 C 24 26, 30 6, 48 10 C 62 13, 66 23, 80 18 C 92 14, 100 18, 116 18"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
          />
        </svg>
      </div>
    )
  }

  if (props.kind === 'character') {
    return (
      <div class="docs-fv docs-fv--character" aria-hidden="true">
        <CreoCharacterSvg persona={defaultPersona} ariaLabel="Creo character preview" />
      </div>
    )
  }

  return (
    <div class="docs-fv docs-fv--editor" aria-hidden="true">
      <div class="docs-fv-editor-box">
        <span class="docs-fv-editor-handle is-tl" />
        <span class="docs-fv-editor-handle is-tr" />
        <span class="docs-fv-editor-handle is-bl" />
        <span class="docs-fv-editor-handle is-br" />
        <span class="docs-fv-editor-line is-title" />
        <span class="docs-fv-editor-line" />
      </div>
      <div class="docs-fv-editor-panel">
        <span class="docs-fv-editor-slider is-a" />
        <span class="docs-fv-editor-slider is-b" />
        <span class="docs-fv-editor-slider is-c" />
      </div>
    </div>
  )
}

export default function Home() {
  const [installTab, setInstallTab] = createSignal<InstallTab>('web')

  return (
    <>
      <section class="docs-hero">
        <div class="docs-hero-copy">
          <p class="docs-hero-eyebrow">Design System · 12 Packages</p>
          <h1 class="docs-hero-title">
            Tokens, shells, motion, and components — for the Creo ecosystem.
          </h1>
          <p class="docs-hero-lead">
            creo-ui は、<strong>Creo エコシステムが利用する各プラットフォーム</strong>
            へ、単一のトークンとデザイン言語を届けるデザインシステムです。
          </p>
          <div class="cu-row cu-wrap cu-gap-s docs-hero-cta">
            <CUButton as={A} variant="primary" href="/ecosystem">
              <CreoIcon name={SHARED.compass} size={16} />
              Ecosystem map
            </CUButton>
            <CUButton as={A} variant="secondary" href="/getting-started">
              Get started
            </CUButton>
            <CUButton as={A} variant="ghost" href="/components">
              Components
            </CUButton>
          </div>
        </div>

        {/* Live surface — 実 creo-ui 部品 + CreoCharacterSvg の生きたショーケース */}
        <div class="docs-hero-surface" aria-hidden="true">
          <div class="docs-hero-surface-glow" />
          <div class="cu-col cu-gap-s docs-hero-floats">
            <article
              class="cu-col cu-gap-s creo-card docs-hero-float docs-hero-float--card"
              data-variant="elevated"
            >
              <div class="cu-row cu-center cu-gap-s docs-hero-float-head">
                <div class="docs-hero-cameo">
                  <CreoCharacterSvg persona={defaultPersona} ariaLabel="Creo preview" />
                </div>
                <div class="docs-hero-float-titles">
                  <div class="docs-hero-float-title">creo-ui ecosystem</div>
                  <div class="docs-hero-float-sub">KDL · Shells · Rhythm · Character</div>
                </div>
                <span class="creo-badge" data-variant="brand">
                  live
                </span>
              </div>
              <div class="cu-row cu-wrap cu-gap-xs">
                <span class="creo-badge" data-variant="success">
                  12 themes
                </span>
                <span class="creo-badge" data-variant="info">
                  70 icons
                </span>
                <span class="creo-badge" data-variant="warning">
                  12 packages
                </span>
              </div>
            </article>

            <div class="docs-hero-float docs-hero-float--actions">
              <span class="creo-badge" data-variant="brand">
                CUEdgeShell
              </span>
              <span class="creo-badge" data-variant="info">
                PresenceStage
              </span>
            </div>
          </div>
        </div>
      </section>

      <section class="docs-highlights" aria-label="主な機能">
        <ul class="docs-highlight-list">
          <For each={FEATURES}>
            {(f) => (
              <li class="docs-highlight-item">
                <FeatureVisual kind={f.kind} />
                <div class="docs-highlight-copy">
                  <h3>{f.title}</h3>
                  <p>{f.body}</p>
                  <A class="docs-feature-cta" href={f.href}>
                    {f.cta}
                  </A>
                </div>
              </li>
            )}
          </For>
        </ul>
      </section>

      <section>
        <h2 class="docs-section-title">全体構造（単一ソース → 各環境）</h2>
        <div class="docs-flow-band">
          <div class="docs-flow-node" data-tier="ssot">
            <strong>KDL / DTCG / SVG</strong>
            <span class="docs-pkg-code">protocol/ · tokens/ · icons/</span>
          </div>
          <div class="docs-flow-node">
            <strong>Web (SolidJS 2 + CSS)</strong>
            <span class="docs-pkg-code">core · shells · layout · frame · rhythm · character</span>
          </div>
          <div class="docs-flow-node">
            <strong>Apple &amp; Rust</strong>
            <span class="docs-pkg-code">CreoUI (SPM) · creo-ui · gpui · inspector</span>
          </div>
        </div>
      </section>

      <section class="docs-quick-install">
        <h2 class="docs-section-title">Install</h2>
        <div class="cu-row cu-wrap cu-gap-xs" style={{ 'margin-bottom': 'var(--spacing-s)' }}>
          <For each={['web', 'motion', 'swift', 'rust'] as const}>
            {(id) => (
              <CUButton
                variant={installTab() === id ? 'primary' : 'secondary'}
                size="s"
                pressed={installTab() === id}
                onClick={() => setInstallTab(id)}
              >
                {INSTALL_SNIPPETS[id].label}
              </CUButton>
            )}
          </For>
        </div>
        <PresenceStage
          activeKey={installTab}
          render={(key) => (
            <pre class="docs-code" style={{ margin: 0 }}>
              <code>{INSTALL_SNIPPETS[key].code}</code>
            </pre>
          )}
        />
        <p class="docs-quick-install-note" style={{ 'margin-top': 'var(--spacing-s)' }}>
          詳しい導入手順は <A href="/getting-started">Getting started</A>、パッケージの選び方は{' '}
          <A href="/ecosystem">Ecosystem map</A> を参照してください。
        </p>
      </section>
    </>
  )
}
