import { expect, test } from 'vitest'
import { inkSteps } from './Keep.tsx'

const stroke = (faint: boolean) => ({ colour: '#e0301e', width: 0.01, faint, points: [[0, 0.5], [0.5, 0.5], [1, 1]] as [number, number][] })

test('strokes of the show go to their slides in points of the slide', () => {
  const steps = inkSteps(new Map([[12, [stroke(false)]], [13, []], [14, [stroke(true)]], [99, [stroke(true)]]]), [10, 11, 12, 13, 14], [960, 540])
  expect(steps.map(([id]) => id)).toEqual(['slide.go', 'office.tool', 'office.point', 'slide.go', 'office.tool', 'office.point', 'office.tool'])
  expect(steps[0]).toEqual(['slide.go', { index: 2 }])
  expect((steps[2]?.[1].events as { kind: string; x: number; y: number }[]).map(({ kind, x, y }) => [kind, x, y])).toEqual([['down', 0, 270], ['drag', 480, 270], ['drag', 960, 540], ['up', 960, 540]])
})
