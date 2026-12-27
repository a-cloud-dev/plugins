import { memo, useEffect, useRef, useState } from 'react'
import { useWords } from '../core/words.ts'
import { useFrame, useHost, useSession } from './host.ts'
import { CSS_SCALE, type Placed } from './layout.ts'
import type { Box, Point } from './model.ts'
import { Annotations } from './layers/Annotations.tsx'
import { Links } from './layers/Links.tsx'
import { Content } from './layers/Content.tsx'
import { Fields } from './layers/Fields.tsx'
import { FormDesign } from './layers/FormDesign.tsx'
import { Marks } from './layers/Marks.tsx'
import { Measuring } from './layers/Measuring.tsx'
import { Live, type LiveShape } from './layers/Live.tsx'
import { TextWriter } from './layers/Writer.tsx'

const MOST_PIXELS = 9_000_000

type Props = { page: number; placed: Placed; left: number; scale: number; near: number; window: readonly [top: number, height: number]; live: LiveShape | null }

export const placedStyle = (box: Box, scale: number) => ({ left: box[0] * scale, top: box[1] * scale, width: box[2] * scale, height: box[3] * scale })
export const pathOf = (points: readonly Point[]): string => points.map(([x, y], at) => `${at ? 'L' : 'M'}${x.toFixed(1)} ${y.toFixed(1)}`).join('')

function paint(canvas: HTMLCanvasElement | null, picture: ImageBitmap): void {
  if (!canvas) return
  if (canvas.width !== picture.width || canvas.height !== picture.height) {
    canvas.width = picture.width
    canvas.height = picture.height
  }
  canvas.getContext('2d')?.drawImage(picture, 0, 0)
}

function useBase(page: number, placed: Placed, scale: number, near: number) {
  const { session } = useHost()
  const canvas = useRef<HTMLCanvasElement>(null)
  const [drawn, setDrawn] = useState(false)
  const stamp = useSession(() => session.stampOf(page))
  const sharp = devicePixelRatio * CSS_SCALE * scale
  const most = Math.sqrt(MOST_PIXELS / Math.max(1, placed.width * placed.height)) * CSS_SCALE * scale
  const used = Math.min(sharp, most)
  useEffect(() => {
    const owner = `base${page}`
    session.painter.ask(owner, { page, scale: used, region: null, stamp }, near, (picture) => {
      paint(canvas.current, picture)
      setDrawn(true)
    })
    return () => session.painter.drop(owner)
  }, [session, page, used, stamp, near])
  return { canvas, drawn, sharp, coarse: used < sharp * 0.98, stamp }
}

function Detail({ page, placed, sharp, window: [top, height], stamp }: { page: number; placed: Placed; sharp: number; window: readonly [number, number]; stamp: number }) {
  const { session } = useHost()
  const canvas = useRef<HTMLCanvasElement>(null)
  const step = Math.max(200, height / 2)
  const from = Math.max(0, Math.floor(top / step) * step)
  const to = Math.min(placed.height, from + height + step)
  const [shown, setShown] = useState<{ from: number; to: number } | null>(null)
  useEffect(() => {
    if (to <= from) return
    const ratio = devicePixelRatio
    const region = [0, Math.round(from * ratio), Math.round(placed.width * ratio), Math.round((to - from) * ratio)] as const
    const owner = `detail${page}`
    const wait = setTimeout(
      () =>
        session.painter.ask(owner, { page, scale: sharp, region, stamp }, 0, (picture) => {
          paint(canvas.current, picture)
          setShown({ from, to })
        }),
      120,
    )
    return () => {
      clearTimeout(wait)
      session.painter.drop(owner)
    }
  }, [session, page, placed.width, sharp, from, to, stamp])
  return <canvas ref={canvas} className="detail" aria-hidden style={shown ? { top: shown.from, height: shown.to - shown.from, width: placed.width } : { display: 'none' }} />
}

function Spoken({ page }: { page: number }) {
  const { session } = useHost()
  const [text, setText] = useState('')
  useEffect(() => {
    let gone = false
    const wait = setTimeout(() => void session.ask<string>({ ask: 'read', page }).then((read) => !gone && setText(read ?? '')), 600)
    return () => {
      gone = true
      clearTimeout(wait)
    }
  }, [session, page])
  return <p className="sr">{text}</p>
}

export const Sheet = memo(function Sheet({ page, placed, left, scale, near, window, live }: Props) {
  const say = useWords()
  const { canvas, drawn, sharp, coarse, stamp } = useBase(page, placed, scale, near)
  const label = useSession((state) => state.view.pages[page]?.label)
  const tool = useFrame((frame) => frame.tool)
  const panel = useFrame((frame) => frame.panel)
  const unit = CSS_SCALE * scale
  return (
    <section className="sheet" data-page={page} data-drawn={drawn} aria-label={say([`Page ${label ?? page + 1}`, `Seite ${label ?? page + 1}`])} style={{ top: placed.top, left, width: placed.width, height: placed.height }}>
      <canvas ref={canvas} aria-hidden />
      {coarse ? <Detail page={page} placed={placed} sharp={sharp} window={window} stamp={stamp} /> : null}
      <Marks page={page} scale={unit} />
      <Annotations page={page} scale={unit} active={(tool === 'select' && panel !== 'form') || tool === 'cover'} />
      <Fields page={page} scale={unit} />
      <Content page={page} scale={unit} />
      <Links page={page} scale={unit} />
      <FormDesign page={page} scale={unit} />
      <TextWriter page={page} scale={unit} />
      <Measuring page={page} scale={unit} />
      {live ? <Live live={live} scale={unit} /> : null}
      <Spoken page={page} />
    </section>
  )
})
