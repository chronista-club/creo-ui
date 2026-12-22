import { For } from 'solid-js'
import { A } from '../ui/RouterLink'
import type { RailSection } from './nav'

export interface RailPeekNavProps {
  section: RailSection
  onNavigate?: () => void
}

/** CURail の peek 領域に描画するセクション別ナビゲーション */
export default function RailPeekNav(props: RailPeekNavProps) {
  return (
    <aside class="creo-sidenav docs-rail-peek" aria-label={`${props.section.label} navigation`}>
      <div class="docs-rail-peek-head">{props.section.label}</div>
      <nav class="docs-rail-peek-nav">
        <For each={props.section.groups}>
          {(group) => (
            <section class="creo-sidenav-group">
              <h2 class="creo-sidenav-title">{group.title}</h2>
              <ul class="creo-sidenav-list">
                <For each={group.items}>
                  {(item) => (
                    <li>
                      <A
                        class="creo-sidenav-link"
                        href={item.href}
                        end={
                          item.href === '/' ||
                          item.href === '/components' ||
                          item.href === '/packages'
                        }
                        onClick={() => props.onNavigate?.()}
                      >
                        <span>{item.label}</span>
                        {item.tag && <span class="creo-sidenav-tag">{item.tag}</span>}
                      </A>
                    </li>
                  )}
                </For>
              </ul>
            </section>
          )}
        </For>
      </nav>
    </aside>
  )
}
