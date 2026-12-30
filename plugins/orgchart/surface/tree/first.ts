import { preorder, type Chart } from '../../page/shared/chart.ts'
import { READABLE } from './camera.ts'
import { layout } from './layout.ts'

const MOST = 400

export function openAtFirst(chart: Chart, width: number): Set<number> {
  let best = new Set(chart.tops.map((seat) => seat.id))
  for (let levels = 2; ; levels += 1) {
    const open = new Set(chart.seats.filter((seat) => seat.depth < levels && seat.team.length > 0).map((seat) => seat.id))
    if (open.size === best.size && levels > 2) return best
    const order = preorder(chart.tops, (seat) => open.has(seat.id))
    if (order.length > MOST || layout(order, open).width * READABLE > width) return best
    best = open
  }
}
