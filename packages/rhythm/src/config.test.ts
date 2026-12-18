import { expect, test } from 'bun:test'
import * as config from './config'

test('Editor resolverを登録・解除でき、無効な値はfallbackへ戻る', () => {
  expect(config.configureRhythm).toBeFunction()
  const restore = config.configureRhythm({ getParam: (key) => (key === 'pulse.bpm' ? 100 : NaN) })
  expect(config.rhythmValue('pulse.bpm', 82.7)).toBe(100)
  expect(config.rhythmValue('presence.lead', 0.55)).toBe(0.55)
  restore()
  expect(config.rhythmValue('pulse.bpm', 82.7)).toBe(82.7)
})

test('route anchor はアプリが登録した経路だけを受け付ける', () => {
  expect(config.rhythmRouteAnchor('/', '/projects/a')).toBeNull()
  const restore = config.configureRhythm({
    matchRoute: (from, to) =>
      from === '/' && to === '/work/a' ? { entityId: 'a', direction: 'to-detail' } : null,
    routeFor: (id, direction) => (direction === 'to-detail' ? `/work/${id}` : '/'),
  })
  expect(config.rhythmRouteAnchor('/', '/work/a')).toEqual({
    entityId: 'a',
    direction: 'to-detail',
  })
  expect(config.rhythmRouteFor('a', 'to-detail')).toBe('/work/a')
  restore()
  expect(config.rhythmRouteAnchor('/', '/work/a')).toBeNull()
})
