export const POINTS_PER_CM = 72 / 2.54
export const SNAP = POINTS_PER_CM / 4
export const DEEP = 18

export const snapped = (points: number): number => Math.round(points / SNAP) * SNAP

export type Scale = { length: number; css: number; zero: number; downwards?: boolean }

export function drawTicks(canvas: HTMLCanvasElement, { length, css, zero, downwards = false }: Scale): void {
  const [width, height] = downwards ? [DEEP, length] : [length, DEEP]
  canvas.width = Math.round(width * devicePixelRatio)
  canvas.height = Math.round(height * devicePixelRatio)
  const pen = canvas.getContext('2d')
  if (!pen) return
  pen.scale(devicePixelRatio, devicePixelRatio)
  pen.fillStyle = getComputedStyle(canvas).color
  pen.font = '9px Inter, system-ui, sans-serif'
  pen.textAlign = 'center'
  const quarter = SNAP * css
  const number = (text: string, at: number) => {
    pen.save()
    pen.translate(downwards ? 12 : at, downwards ? at : 12)
    if (downwards) pen.rotate(-Math.PI / 2)
    pen.fillText(text, 0, 0)
    pen.restore()
  }
  for (let step = Math.ceil(-zero / quarter); zero + step * quarter < length; step += 1) {
    const at = zero + step * quarter
    const [from, long] = step % 2 === 0 ? [6, 6] : [8, 2]
    if (step % 4 !== 0) downwards ? pen.fillRect(from, Math.round(at), long, 1) : pen.fillRect(Math.round(at), from, 1, long)
    else if (step !== 0) number(String(Math.abs(step / 4)), at)
  }
}
