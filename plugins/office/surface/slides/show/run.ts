import { useCallback, useEffect, useRef, useState, type RefObject } from 'react'
import type { SlidesSession } from '../session.ts'

export type Told = { slide: number; id: number; step: number; steps: number; ended: boolean; busy: boolean; timed: boolean; next: number | null; order: readonly number[]; loops: boolean }
export type Step = 'next' | 'back' | 'to' | 'start' | 'tick'

const IDLE_MS = 200

export const clock = (): number => performance.now() / 1000

export function useShow(session: SlidesSession, from: number | null, canvas: RefObject<HTMLCanvasElement | null>, onEnd: () => void, byHand = false) {
  const [told, setTold] = useState<Told | null>(null)
  const latest = useRef<Told | null>(null)
  const drawing = useRef(false)
  const again = useRef(false)
  const end = useRef(onEnd)
  end.current = onEnd
  const take = useCallback((next: Told | null) => {
    if (!next) return end.current()
    const now = latest.current
    latest.current = next
    if (!now || JSON.stringify(now) !== JSON.stringify(next)) setTold(next)
  }, [])
  const draw = useCallback(async () => {
    const target = canvas.current
    if (!target?.parentElement) return
    if (drawing.current) return void (again.current = true)
    drawing.current = true
    const dense = Math.min(devicePixelRatio, latest.current?.busy ? 1 : 2)
    const { clientWidth, clientHeight } = target.parentElement
    const [width, height] = session.store.get().view.size
    const scale = Math.min((clientWidth * dense) / width, (clientHeight * dense) / height)
    const wide = Math.round(width * scale)
    const picture = await session.drawn('frame', wide, clock(), wide, Math.round(height * scale))
    if (picture) {
      target.width = picture.width
      target.height = picture.height
      target.getContext('2d')?.putImageData(picture, 0, 0)
    }
    target.hidden = !picture
    drawing.current = false
    if (!again.current) return
    again.current = false
    void draw()
  }, [session, canvas])
  const step = useCallback(async (kind: Step, value = 0) => (take(await session.engine.call<Told | null>('advance', kind, value, clock())), draw()), [session, take, draw])
  const touch = useCallback(
    async (x: number, y: number) => {
      const done = await session.engine.call<{ left?: boolean; open?: string; show: Told | null }>('touched', x, y, clock())
      take(done.left ? null : done.show)
      await draw()
      return done.open ?? null
    },
    [session, take, draw],
  )
  useEffect(() => {
    void session.engine.call<Told | null>('present', from ?? undefined, byHand).then(() => step('start'))
  }, [session, from, step, byHand])
  const busy = told?.busy === true
  const timed = told?.timed === true && !told.ended
  useEffect(() => {
    if (!busy && !timed) return
    let left = false
    const beat = async () => {
      while (!left) {
        await step('tick')
        await new Promise<unknown>((next) => (busy ? requestAnimationFrame(next) : setTimeout(next, IDLE_MS)))
      }
    }
    void beat()
    return () => void (left = true)
  }, [busy, timed, step])
  useEffect(() => session.onView(() => void (latest.current && step('tick'))), [session, step])
  useEffect(() => {
    const resized = () => void draw()
    addEventListener('resize', resized)
    return () => removeEventListener('resize', resized)
  }, [draw])
  return { told, step, touch, draw }
}
