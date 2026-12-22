import { CUEdgeShell, CUPageShell, CURail } from '@chronista-club/creo-ui/shells'
import { useLocation, useNavigate } from '@solidjs/router'
import type { JSX } from '@solidjs/web'
import { createEffect, createSignal, onSettled } from 'solid-js'
import Footer from './Footer'
import Header from './Header'
import { buildRailRegistry, NAV_SECTIONS, railPathnameFor, sectionForPath } from './nav'
import RailPeekNav from './Sidebar'

function isCompactViewport(): boolean {
  if (typeof window === 'undefined') return false
  return window.innerWidth <= 920
}

export default function Layout(props: { children?: JSX.Element }) {
  const location = useLocation()
  const navigate = useNavigate()
  const [peekOpen, setPeekOpen] = createSignal(true)

  onSettled(() => {
    if (isCompactViewport()) setPeekOpen(false)
  })

  // モバイル幅で別ページへ遷移したら peek を畳んで本文を見せる
  createEffect(
    () => location.pathname,
    () => {
      if (isCompactViewport()) setPeekOpen(false)
    },
  )

  const handleRailNavigate = (railRoute: string) => {
    const target = NAV_SECTIONS.find((s) => s.railRoute === railRoute)
    if (!target) return
    const current = sectionForPath(location.pathname)
    if (current.id === target.id) {
      setPeekOpen((prev) => !prev)
      return
    }
    setPeekOpen(true)
    const dest = target.defaultHref === '/' ? '/creo-ui/' : `/creo-ui${target.defaultHref}`
    navigate(dest)
  }

  const registry = buildRailRegistry((section) => () => (
    <RailPeekNav
      section={section}
      onNavigate={() => {
        if (isCompactViewport()) setPeekOpen(false)
      }}
    />
  ))

  return (
    <CUEdgeShell
      class="docs-shell"
      upEdge={<Header peekOpen={peekOpen()} onTogglePeek={() => setPeekOpen((v) => !v)} />}
      leftEdge={
        <CURail
          registry={registry}
          pathname={railPathnameFor(location.pathname)}
          onNavigate={handleRailNavigate}
          peekOpen={peekOpen()}
          peekWidth={248}
          keepPeeksMounted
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
