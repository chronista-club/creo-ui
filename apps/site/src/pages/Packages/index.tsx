import { CUButton } from '@chronista-club/creo-ui/controls'
import { CreoIcon, SHARED } from '@chronista-club/creo-ui-icons-web'
import { PresenceStage } from '@chronista-club/creo-ui-rhythm/solid'
import { createSignal, For } from 'solid-js'
import { A } from '../../ui/RouterLink'

type PkgTab = 'shells' | 'motion' | 'native' | 'editor'

const TABS: readonly { id: PkgTab; label: string }[] = [
  { id: 'shells', label: 'Shells & Layout' },
  { id: 'motion', label: 'Rhythm · Frame · Character' },
  { id: 'native', label: 'Apple · Rust · GPUI' },
  { id: 'editor', label: 'Editor Host & Inspector' },
]

const TAB_CONTENT: Record<
  PkgTab,
  {
    summary: string
    items: readonly { title: string; pkg: string; desc: string; href: string }[]
  }
> = {
  shells: {
    summary: '画面の外枠（App Layout）や 2D ペイン分割など、空間配置を担う層です。',
    items: [
      {
        title: 'App Layout（外枠・レール・本文）',
        pkg: '@chronista-club/creo-ui/shells',
        desc: 'CUEdgeShell・CURail・CUPageShell・CUFacetGrid。ライブで枠の開閉を試せます。',
        href: '/packages/shells',
      },
      {
        title: '2D Pane Layout Engine',
        pkg: '@chronista-club/creo-ui-layout',
        desc: '分割・リサイズ・スナップ・トランジションを担うエンジンとライブデモ（PaneStage）です。',
        href: '/lab/layout',
      },
    ],
  },
  motion: {
    summary: '呼吸・拍動・3D 空間移動・キャラクター表現を共通の時間軸で扱う層です。',
    items: [
      {
        title: 'Rhythm & Presence',
        pkg: '@chronista-club/creo-ui-rhythm',
        desc: '単一 RAF 時計・BPM テンポ定規・PresenceStage による滑らかなビュー受け渡しです。',
        href: '/packages/rhythm',
      },
      {
        title: 'Frame System',
        pkg: '@chronista-club/creo-ui-frame',
        desc: '3D Frame・FLIP・spring・timeline を同梱するモーション基盤です。',
        href: '/lab/frame',
      },
      {
        title: 'Creo Character',
        pkg: '@chronista-club/creo-character',
        desc: 'CreoPersona v1 と直交感情/注意エンジン、SVG / Three.js / Solid エディタです。',
        href: '/packages/character',
      },
    ],
  },
  native: {
    summary: '同じ KDL テーマと 70 共有アイコンをそのままネイティブ UI へ届ける層です。',
    items: [
      {
        title: 'Apple / Rust / GPUI',
        pkg: 'CreoUI · creo-ui · creo-ui-gpui',
        desc: 'SwiftUI（CUPinnableTabBar / CURail）・ratatui / egui・GPUI 0.3 の 15 プリミティブを提供します。',
        href: '/packages/native',
      },
      {
        title: 'Shared 70 Icons',
        pkg: '@chronista-club/creo-ui-icons-web',
        desc: 'Web / Swift / GPUI 共通の 70 意味名アイコンと Iconify アダプタです。',
        href: '/icons',
      },
    ],
  },
  editor: {
    summary: '稼働中の画面を壊さずにパラメータを調整する Headless + 外部 Inspector 層です。',
    items: [
      {
        title: 'Editor Host',
        pkg: '@chronista-club/creo-ui-editor-host',
        desc: 'Content 非侵襲の 2px アウトライン専用オーバーレイと Editor Link 通信層です。',
        href: '/concepts/editor-mode',
      },
      {
        title: 'Creo Inspector',
        pkg: 'creo-ui-inspector',
        desc: 'Web / GPUI アプリへ接続してライブ編集を行う単体 GPUI Inspector（ROTO / LPD8 等対応）です。',
        href: '/packages/native',
      },
    ],
  },
}

export default function PackagesIndex() {
  const [tab, setTab] = createSignal<PkgTab>('shells')

  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Packages</p>
        <h1>Packages — 説明とライブ実験をひとまとめに</h1>
        <p class="docs-page-lead">
          このサイト自体が <code>shells</code>・<code>controls</code>・<code>icons-web</code>・
          <code>rhythm</code>・<code>character</code>・<code>editor-host</code>{' '}
          を実際に使って動いています。各パッケージのすぐ隣で「試す」デモを開けます。
        </p>
      </header>

      <section>
        <div class="cu-row cu-wrap cu-gap-xs" role="tablist" aria-label="Package layers">
          <For each={TABS}>
            {(t) => (
              <CUButton
                variant={tab() === t.id ? 'primary' : 'secondary'}
                size="s"
                role="tab"
                aria-selected={tab() === t.id ? 'true' : 'false'}
                pressed={tab() === t.id}
                onClick={() => setTab(t.id)}
              >
                {t.label}
              </CUButton>
            )}
          </For>
        </div>

        <div style={{ 'margin-top': 'var(--spacing-m)' }}>
          <PresenceStage
            activeKey={tab}
            render={(key) => {
              const section = TAB_CONTENT[key]
              return (
                <div class="docs-stage-panel">
                  <p
                    style={{ margin: '0 0 var(--spacing-m)', color: 'var(--color-text-secondary)' }}
                  >
                    {section.summary}
                  </p>
                  <div class="docs-grid-auto">
                    <For each={section.items}>
                      {(item) => (
                        <article
                          class="creo-card docs-pkg-card"
                          data-variant="outlined"
                          data-padding="m"
                        >
                          <h3 style={{ margin: 0, 'font-size': 'var(--typography-title-card)' }}>
                            {item.title}
                          </h3>
                          <code class="docs-pkg-code">{item.pkg}</code>
                          <p
                            style={{
                              margin: '4px 0 auto',
                              color: 'var(--color-text-secondary)',
                            }}
                          >
                            {item.desc}
                          </p>
                          <div style={{ 'padding-top': 'var(--spacing-xs)' }}>
                            <A class="cu-row cu-center cu-gap-xs" href={item.href}>
                              <span>詳細へ</span>
                              <CreoIcon name={SHARED.arrowRight} size={14} />
                            </A>
                          </div>
                        </article>
                      )}
                    </For>
                  </div>
                </div>
              )
            }}
          />
        </div>
      </section>
    </>
  )
}
