# Rhythm package

Status: Draft — 2026-12-15
Memory: `mem_1Chxvq4vBPGbtzYGYiyAx9`; TempoRuler decision `mem_1Ci36YPAVNTXckCYUK2afV`

`packages/rhythm` is the shared home for the beat clock, Presence state machines and staged anchor motion proven in `anycreative.tech`. `./core` is calculation-only and does not load DOM, JSX or Solid. `./solid` owns Solid 2 controllers, the RAF loop, scroll tracking, WAAPI anchor transition and `PresenceStage`.

The tempo ruler separates the engine domain `[30, 240]` from the primary UI window `[52.7, 142.7]`. Base `82.7` sits at one third, with stops at base minus 30, base, base plus 30 and base plus 60. BPM remains the master timing source; `cycleBeats` controls the breathing pulse duration.

The migration keeps `core.ts` and its original 19 tests unchanged except for the source of the default BPM. App-specific Editor values and route conventions are injected through `configureRhythm`. Its restore function is called during app teardown. Explicit anchor capture can pass routes directly. Solid controllers release their RAF subscription on disposal; the stage releases scroll tracking on unmount. The `@chronista-club/creo-ui-frame/motion` dependency supplies measurement and reduced-motion detection.

Do not put app routes or Editor Host imports in the package, import `./solid` from `./core`, or hand-edit built `dist`. Do not publish a manual tag: the normal nightly-to-main release flow creates `rhythm-v*` and dispatches the OIDC workflow. npm Trusted Publisher for `publish-rhythm.yml` must be configured before release.

## Status log

- 2026-12-15: initial 1:1 port from `anycreative.tech` source, TempoRuler API, optional app adapters and Solid 2 lifecycle adaptation. Draft PR validation pending.
- 2026-12-15: PR #250 CI の clean checkout 型解決を source path で修正。独立レビューで見つかった Solid 2 同一ターンの Anchor/Pulse/Presence 状態と scroll 初期同期を RED→GREEN で修正。
- 2026-12-15: clean checkout の runtime test は frame の配布物を先に build してから rhythm の import テストを実行する。
- 2026-12-15: Reduce Motion の切替完了を `startStepperIfNeeded` に集約。終端化の先取りによる `onSettled` / Anchor cleanup の欠落を再現テストで修正。
- 2026-12-15: 完了通知を pending な遷移の終端処理へ集約し、最初の RAF 前の反転でも一度通知する。完了 callback 内の新しい購読が予約した RAF を tick 末尾で上書きしない。両ケースを RED→GREEN で検証。
