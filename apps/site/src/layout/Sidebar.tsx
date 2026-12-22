import { CreoIcon, SHARED } from '@chronista-club/creo-ui-icons-web'
import { For, Show } from 'solid-js'
import { A } from '../ui/RouterLink'
import { NAV_SECTIONS, type RailSection } from './nav'

export interface RailPeekProps {
  section: RailSection
  expanded: boolean
  onSelectSection: (section: RailSection) => void
  onToggleExpanded: () => void
  onNavigateLink?: () => void
}

/**
 * 同じ 1 本のサイドバーの「しまった版（rail: 48px）」⇄「開いた版（peek: 260px）」。
 * 二重の縦帯にせず、開いたときは上端の横バーに同じセクションアイコンが並ぶ。
 */
export default function RailPeek(props: RailPeekProps) {
  return (
    <aside
      class={`creo-sidenav docs-railpeek ${props.expanded ? 'is-peek' : 'is-rail'}`}
      aria-label="documentation navigation"
    >
      <div class="docs-railpeek-bar" role="tablist" aria-label="sections">
        <For each={NAV_SECTIONS}>
          {(sec) => {
            const active = () => sec.id === props.section.id
            return (
              <button
                type="button"
                class="docs-railpeek-icon"
                role="tab"
                aria-selected={active() ? 'true' : 'false'}
                aria-label={sec.label}
                title={sec.label}
                data-active={active() ? 'true' : undefined}
                onClick={() => props.onSelectSection(sec)}
              >
                <CreoIcon name={sec.iconName} size={18} />
              </button>
            )
          }}
        </For>
        <button
          type="button"
          class="docs-railpeek-icon docs-railpeek-toggle"
          aria-label={props.expanded ? 'rail に畳む' : 'peek を開く'}
          title={props.expanded ? 'rail に畳む' : 'peek を開く'}
          aria-expanded={props.expanded ? 'true' : 'false'}
          onClick={props.onToggleExpanded}
        >
          <CreoIcon name={props.expanded ? SHARED.chevronLeft : SHARED.chevronRight} size={16} />
        </button>
      </div>

      <Show when={props.expanded}>
        <nav class="docs-rail-peek-nav" aria-label={`${props.section.label} links`}>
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
                          onClick={() => props.onNavigateLink?.()}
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
      </Show>
    </aside>
  )
}
