# @chronista-club/creo-ui-rhythm

Shared beat clock, presence handoff and two-stage anchor motion. The calculation layer is plain TypeScript; the Solid 2 binding lives at `./solid`.

```ts
import { DEFAULT_TEMPO_RULER, tempoAt, createPresence, stepPresence } from '@chronista-club/creo-ui-rhythm'
import { configureRhythm, PresenceStage } from '@chronista-club/creo-ui-rhythm/solid'

const bpm = tempoAt(1 / 3) // 82.7 BPM
const entering = stepPresence(createPresence('entering'), { dt: 0.016, bpm })
```

`DEFAULT_TEMPO_RULER` has domain `[30, 240]`, base `82.7`, selection window `[52.7, 142.7]`, and four stops at `52.7`, `82.7`, `112.7`, `142.7` BPM. The selection window is the UI's primary range; the domain is the full engine range.

To connect optional Editor values and route anchors, register an adapter during app setup:

```ts
const restoreRhythm = configureRhythm({
  getParam: (key, fallback) => editorNumber(key) ?? fallback,
  matchRoute: (from, to) => {
    if (from === '/' && to.startsWith('/projects/'))
      return { entityId: decodeURIComponent(to.slice('/projects/'.length)), direction: 'to-detail' }
    if (from.startsWith('/projects/') && to === '/')
      return { entityId: decodeURIComponent(from.slice('/projects/'.length)), direction: 'to-list' }
    return null
  },
  routeFor: (id, direction) => direction === 'to-detail' ? `/projects/${encodeURIComponent(id)}` : '/',
})
// Call restoreRhythm during app teardown.
```

`getParam` may resolve from Editor Host or any app state. Invalid numbers use the fallback. `matchRoute` is required for automatic route-anchor capture; the package has no route convention. Explicit `captureProjectAnchor` calls should pass `toRoute` or configure `routeFor`.

`createStandalonePresence` returns `dispose()` for controllers outside a Solid owner. `createPresenceController` releases its animation stepper when its owner is disposed. `PresenceStage` releases its scroll tracker on unmount.

Source: `anycreative.tech` `src/lib/rhythm/` at `c9fc2606e810b07031c7ffb5e9c39df4d36ba28b`. Core behavior and its original tests were ported directly. The app-specific tempo, Editor lookup, route matching, Solid 2 syntax and lifecycle cleanup are the migration seams.
