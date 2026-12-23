import { useEffect, useRef, type PointerEvent } from 'react'

export type Pen = { kind: 'arrow' | 'laser' | 'pen' | 'highlighter' | 'eraser'; colour: string }
export type Stroke = { colour: string; width: number; faint: boolean; points: [number, number][] }
export type Strokes = Map<number, Stroke[]>

function paint(canvas: HTMLCanvasElement, strokes: readonly Stroke[]): void {
  const box = canvas.getBoundingClientRect()
  const dense = devicePixelRatio
  canvas.width = Math.round(box.width * dense)
  canvas.height = Math.round(box.height * dense)
  const pen = canvas.getContext('2d')
  if (!pen) return
  pen.lineCap = 'round'
  pen.lineJoin = 'round'
  for (const { colour, width, faint, points } of strokes) {
    pen.globalAlpha = faint ? 0.4 : 1
    pen.strokeStyle = colour
    pen.lineWidth = width * canvas.width
    pen.beginPath()
    points.forEach(([x, y], at) => (at ? pen.lineTo(x * canvas.width, y * canvas.height) : pen.moveTo(x * canvas.width, y * canvas.height)))
    pen.stroke()
  }
}

export function Ink({ slide, pen, strokes, changed, onChange }: { slide: number; pen: Pen; strokes: Strokes; changed: number; onChange: () => void }) {
  const canvas = useRef<HTMLCanvasElement>(null)
  const now = useRef<Stroke | null>(null)
  const spot = useRef<HTMLElement>(null)
  const list = strokes.get(slide) ?? []
  const show = () => canvas.current && paint(canvas.current, now.current ? [...(strokes.get(slide) ?? []), now.current] : (strokes.get(slide) ?? []))
  useEffect(() => {
    show()
    addEventListener('resize', show)
    return () => removeEventListener('resize', show)
  }, [slide, changed, list.length])
  const at = (event: PointerEvent): [number, number] => {
    const box = event.currentTarget.getBoundingClientRect()
    return [(event.clientX - box.left) / box.width, (event.clientY - box.top) / box.height]
  }
  const erase = ([x, y]: readonly [number, number]) => {
    const left = list.filter(({ points }) => points.every(([px, py]) => Math.hypot(px - x, py - y) > 0.015))
    if (left.length === list.length) return
    strokes.set(slide, left)
    onChange()
  }
  const draws = pen.kind === 'pen' || pen.kind === 'highlighter'
  return (
    <>
      <canvas
        ref={canvas}
        className={`ink ${pen.kind}`}
        aria-hidden
        onClick={(event) => (draws || pen.kind === 'eraser') && event.stopPropagation()}
        onPointerDown={(event) => {
          event.stopPropagation()
          event.currentTarget.setPointerCapture(event.pointerId)
          if (draws) now.current = { colour: pen.colour, width: pen.kind === 'pen' ? 0.0028 : 0.014, faint: pen.kind === 'highlighter', points: [at(event), at(event)] }
          if (pen.kind === 'eraser') erase(at(event))
        }}
        onPointerMove={(event) => {
          const [x, y] = at(event)
          if (spot.current) spot.current.style.cssText = `left:${x * 100}%;top:${y * 100}%`
          if (now.current) {
            now.current.points.push([x, y])
            show()
          } else if (pen.kind === 'eraser' && event.buttons) erase([x, y])
        }}
        onPointerUp={() => {
          if (!now.current) return
          strokes.set(slide, [...list, now.current])
          now.current = null
          onChange()
        }}
      />
      {pen.kind === 'laser' ? <i ref={spot} className="laser" /> : null}
    </>
  )
}
