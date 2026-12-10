import pkg from '../../../../packages/core/package.json'
import { A } from '../ui/RouterLink'
import ThemeSwitcher from './ThemeSwitcher'

/** Site header (height synced with `--docs-header-height`). */
export default function Header() {
  return (
    <header class="creo-header docs-header" data-variant="app" data-sticky="true">
      <A class="creo-header-logo" href="/">
        Creo UI
        <span class="creo-badge" data-size="s">
          v{pkg.version}
        </span>
      </A>
      <nav class="creo-header-nav" aria-label="primary">
        <A href="/getting-started">Get started</A>
        <A href="/components">Components</A>
        <A href="/lab/editor">Lab</A>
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
          GitHub
        </a>
      </div>
    </header>
  )
}
