import type { EngineSession } from '@/ui/editor/engine/session'

const MAX_SCALE = 4

export type Sizes = { pixels: number; width: number; height: number; cssWidth: number; cssHeight: number }

export function sizesOf(scale: number, slide: { w: number; h: number }, ratio: number): Sizes {
  const pixels = Math.min(MAX_SCALE, Math.max(0.05, scale * ratio))
  return { pixels, width: Math.max(1, Math.round(slide.w * pixels)), height: Math.max(1, Math.round(slide.h * pixels)), cssWidth: slide.w * scale, cssHeight: slide.h * scale }
}

export function paintSlide(session: EngineSession, canvas: HTMLCanvasElement | null, page: number, slide: { w: number; h: number }, pixels: number): void {
  if (!canvas) return
  void session
    .tile({ page, x: 0, y: 0, w: slide.w, h: slide.h, scale: pixels })
    .then((raster) => {
      if (!canvas.isConnected) return
      canvas.width = raster.width
      canvas.height = raster.height
      canvas.getContext('2d')?.putImageData(new ImageData(raster.rgba, raster.width, raster.height), 0, 0)
    })
    .catch(() => canvas.getContext('2d')?.clearRect(0, 0, canvas.width, canvas.height))
}
