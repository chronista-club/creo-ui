import { CUEdgeShell, CUPageShell } from '@chronista-club/creo-ui/shells'
import { useLocation, useNavigate } from '@solidjs/router'
import type { JSX } from '@solidjs/web'
import { createEffect, createMemo, createSignal, onSettled } from 'solid-js'
import Footer from './Footer'
import Header from './Header'
import { type RailSection, sectionForPath } from './nav'
import RailPeek from './Sidebar'

function isCompactViewport(): boolean {
  if (typeof window === 'undefined') return false
  return window.innerWidth <= 920
}

export default function Layout(props: { children?: JSX.Element }) {
  const location = useLocation()
  const navigate = useNavigate()
  const [expanded, setExpanded] = createSignal(true)
  const currentSection = createMemo(() => sectionForPath(location.pathname))

  onSettled(() => {
    if (isCompactViewport()) setExpanded(false)
  })

  createEffect(
    () => location.pathname,
    () => {
      if (isCompactViewport()) setExpanded(false)
    },
  )

  const handleSelectSection = (target: RailSection) => {
    if (currentSection().id === target.id) {
      setExpanded((prev) => !prev)
      return
    }
    setExpanded(true)
    const dest = target.defaultHref === '/' ? '/creo-ui/' : `/creo-ui${target.defaultHref}`
    navigate(dest)
  }

  return (
    <CUEdgeShell
      class="docs-shell"
      upEdgeSpan="full"
      downEdgeSpan="full"
      upEdge={<Header />}
      leftEdge={
        <RailPeek
          section={currentSection()}
          expanded={expanded()}
          onSelectSection={handleSelectSection}
          onToggleExpanded={() => setExpanded((prev) => !prev)}
          onNavigateLink={() => {
            if (isCompactViewport()) setExpanded(false)
          }}
        />
      }
    >
      <CUPageShell maxWidth="1160px" class="docs-page-shell">
        <div class="cu-col docs-main">
          <article class="docs-article">{props.children}</article>
          <Footer />
        </div>
      </CUPageShell>
    </CUEdgeShell>
  )
}
