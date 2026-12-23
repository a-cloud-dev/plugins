import type { EdgeText, Margins } from '../types.ts'

const USUAL = 10

export function edgeText(pen: CanvasRenderingContext2D, texts: readonly EdgeText[], { width, margins }: { width: number; margins: Margins }, y: number, colour = '#111111'): void {
  texts.forEach(({ text, bold, italic, size: given }, at) => {
    if (!text) return
    const size = given ?? USUAL
    pen.font = `${italic ? 'italic ' : ''}${bold ? '700 ' : ''}${size}px "Office Narrow", Carlito, sans-serif`
    pen.fillStyle = colour
    pen.textAlign = (['left', 'center', 'right'] as const)[at] ?? 'left'
    const x = [margins[0], width / 2, width - margins[1]][at] ?? margins[0]
    text.split('\n').forEach((line, row) => pen.fillText(line, x, y + row * size * 1.2))
  })
}
