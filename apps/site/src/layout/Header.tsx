import { CreoIcon } from '@chronista-club/creo-ui-icons-web'
import { BRAND } from '@chronista-club/creo-ui-icons-web/registry/brand'
import {
  pulseCreoClick,
  setCreoPulseHover,
  subscribeFieldPulse,
} from '@chronista-club/creo-ui-rhythm/solid'
import { useLocation } from '@solidjs/router'
import { createMemo, onCleanup, Show } from 'solid-js'
import CreoBrandIcon from '../ui/CreoBrandIcon'
import { A } from '../ui/RouterLink'
import { breadcrumbForPath } from './nav'
import ThemeSwitcher from './ThemeSwitcher'

/**
 * Site header (`CUEdgeShell` の `upEdge`)。
 * 地: ブランドアンカー（左） / 図: 現在地パンくず・ThemeSwitcher / 裏: GitHub アイコン（右）。
 * グローバルナビ 4 項目は `rail ⇄ peek` に一本化し、バージョン表記は置かない。
 */
export default function Header() {
  onCleanup(subscribeFieldPulse())
  const location = useLocation()
  const crumb = createMemo(() => breadcrumbForPath(location.pathname))

  return (
    <header class="creo-header docs-header" data-variant="app">
      <A
        class="creo-header-logo docs-header-logo"
        href="/"
        onPointerEnter={() => setCreoPulseHover(true)}
        onPointerLeave={() => setCreoPulseHover(false)}
        onClick={() => pulseCreoClick()}
      >
        <CreoBrandIcon size={20} />
        <span>Creo UI</span>
      </A>

      <Show when={crumb().page}>
        {(page) => (
          <nav class="docs-header-crumb" aria-label="breadcrumb">
            <span class="docs-header-crumb-sep" aria-hidden="true">
              /
            </span>
            <A class="docs-header-crumb-section" href={crumb().section.defaultHref}>
              {crumb().section.label}
            </A>
            <span class="docs-header-crumb-sep" aria-hidden="true">
              /
            </span>
            <span class="docs-header-crumb-page" aria-current="page">
              {page()}
            </span>
          </nav>
        )}
      </Show>

      <div class="creo-header-actions">
        <ThemeSwitcher />
        <a
          class="creo-btn docs-icon-btn"
          data-variant="ghost"
          data-size="s"
          href="https://github.com/chronista-club/creo-ui"
          target="_blank"
          rel="noopener noreferrer"
          aria-label="GitHub repository"
          title="GitHub"
        >
          <CreoIcon name={BRAND.github} size={17} />
        </a>
      </div>
    </header>
  )
}
