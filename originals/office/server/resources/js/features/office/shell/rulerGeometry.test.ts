import { describe, expect, test } from 'vitest'
import { CM_PX, rulerTicks, tickPath } from './rulerGeometry'

describe('rulerTicks', () => {
  test('labels full centimetres on both sides of zero', () => {
    const ticks = rulerTicks(0, CM_PX * 4, CM_PX * 2, CM_PX)
    const labels = ticks.filter((tick) => tick.label !== null).map((tick) => tick.label)
    expect(labels).toEqual([2, 1, 0, 1, 2])
  })

  test('has eight steps per centimetre with graded lengths', () => {
    const ticks = rulerTicks(0, CM_PX, 0, CM_PX)
    expect(ticks).toHaveLength(9)
    expect(ticks.map((tick) => tick.length)).toEqual([6, 2, 2, 2, 4, 2, 2, 2, 6])
  })

  test('stands every tick on one baseline', () => {
    const path = tickPath(rulerTicks(0, CM_PX / 4, 0, CM_PX), 18)
    const bottoms = [...path.matchAll(/M[\d.]+ ([\d.]+)v(\d+)/g)].map((match) => Number(match[1]) + Number(match[2]))
    expect(new Set(bottoms)).toEqual(new Set([15]))
  })
})
