import { CUButton } from '@chronista-club/creo-ui/controls'
import { CreoIcon, SHARED } from '@chronista-club/creo-ui-icons-web'
import {
  pulseCreoClick,
  setCreoPulseHover,
  sharedPulse,
  subscribeFieldPulse,
} from '@chronista-club/creo-ui-rhythm/solid'
import { onCleanup } from 'solid-js'
import pkg from '../../../../packages/core/package.json'
import { A } from '../ui/RouterLink'
import ThemeSwitcher from './ThemeSwitcher'

export interface HeaderProps {
  peekOpen: boolean
  onTogglePeek: () => void
}

/** Site header (`CUEdgeShell` の `upEdge`。高さは `--docs-header-height` と同期) */
export default function Header(props: HeaderProps) {
  onCleanup(subscribeFieldPulse())

  return (
    <header class="creo-header docs-header" data-variant="app">
      <div class="cu-row cu-center cu-gap-s">
        <span class="docs-peek-toggle">
          <CUButton
            variant="ghost"
            size="s"
            aria-label={props.peekOpen ? 'サイドバーを閉じる' : 'サイドバーを開く'}
            aria-expanded={props.peekOpen ? 'true' : 'false'}
            onClick={props.onTogglePeek}
          >
            <CreoIcon name={SHARED.sidebarLeft} size={18} />
          </CUButton>
        </span>
        <A
          class="creo-header-logo docs-header-logo"
          href="/"
          onPointerEnter={() => setCreoPulseHover(true)}
          onPointerLeave={() => setCreoPulseHover(false)}
          onClick={() => pulseCreoClick()}
        >
          <span
            class="docs-rhythm-dot"
            aria-hidden="true"
            style={{
              opacity: String((0.45 + 0.55 * Math.min(1, sharedPulse().uiBeat)).toFixed(3)),
              transform: `scale(${(0.85 + 0.28 * Math.min(1, sharedPulse().creoBeat)).toFixed(3)})`,
            }}
          />
          <span>Creo UI</span>
          <span class="creo-badge" data-size="s">
            v{pkg.version}
          </span>
        </A>
      </div>
      <nav class="creo-header-nav" aria-label="primary">
        <A href="/ecosystem">Ecosystem</A>
        <A href="/foundations/principles">Foundations</A>
        <A href="/components">Components</A>
        <A href="/packages">Packages</A>
      </nav>
      <div class="creo-header-actions">
        <ThemeSwitcher />
        <a
          class="creo-btn"
          data-variant="ghost"
          data-size="s"
          href="https://github.com/chronista-club/creo-ui"
          target="_blank"
          rel="noopener noreferrer"
        >
          <CreoIcon name={SHARED.externalLink} size={15} />
          GitHub
        </a>
      </div>
    </header>
  )
}
