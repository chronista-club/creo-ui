import { CreoIcon, SHARED } from '@chronista-club/creo-ui-icons-web'
import {
  pulseCreoClick,
  setCreoPulseHover,
  subscribeFieldPulse,
} from '@chronista-club/creo-ui-rhythm/solid'
import { onCleanup } from 'solid-js'
import pkg from '../../../../packages/core/package.json'
import CreoBrandIcon from '../ui/CreoBrandIcon'
import { A } from '../ui/RouterLink'
import ThemeSwitcher from './ThemeSwitcher'

/** Site header (`CUEdgeShell` の `upEdge`。高さは `--docs-header-height` と同期) */
export default function Header() {
  onCleanup(subscribeFieldPulse())

  return (
    <header class="creo-header docs-header" data-variant="app">
      <A
        class="creo-header-logo docs-header-logo"
        href="/"
        onPointerEnter={() => setCreoPulseHover(true)}
        onPointerLeave={() => setCreoPulseHover(false)}
        onClick={() => pulseCreoClick()}
      >
        <CreoBrandIcon size={22} />
        <span>Creo UI</span>
        <span class="creo-badge" data-size="s">
          v{pkg.version}
        </span>
      </A>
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
