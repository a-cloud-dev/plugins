import { devicePixelRatio } from '@/ui/hooks/usePageRaster'
import type { EngineSession } from '@/ui/editor/engine/session'
import { paintSlide, sizesOf } from './tile'

type Props = { session: EngineSession; page: number; scale: number; slide: { w: number; h: number }; revision: number; className?: string }

export function SlideImage({ session, page, scale, slide, revision, className }: Props) {
  const sizes = sizesOf(scale, slide, devicePixelRatio())
  return <canvas key={`${page}:${revision}`} ref={(canvas) => paintSlide(session, canvas, page, slide, sizes.pixels)} width={sizes.width} height={sizes.height} data-slide-image={page} className={className} style={{ width: sizes.cssWidth, height: sizes.cssHeight }} aria-hidden />
}
