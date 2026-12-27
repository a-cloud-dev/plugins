import { useEffect, useRef, useState } from 'react'
import type { Model } from './model.ts'
import { thumbsOf, type Thumbs, type Wanted } from './thumbs.ts'
import type { Point } from './types.ts'

type Props = { thumbs: Thumbs; wanted: Omit<Wanted, 'width'>; width: number; size: Point }

export function Thumb({ thumbs, wanted, width, size }: Props) {
  const canvas = useRef<HTMLCanvasElement>(null)
  const [near, setNear] = useState(false)
  useEffect(() => {
    if (!canvas.current) return
    const watch = new IntersectionObserver(([seen]) => setNear(seen?.isIntersecting === true), { rootMargin: '300px' })
    watch.observe(canvas.current)
    return () => watch.disconnect()
  }, [])
  const sharp = Math.round(width * Math.min(2, devicePixelRatio))
  const { method, stamp, args } = wanted
  useEffect(() => {
    if (near && canvas.current) return thumbs.want(canvas.current, { method, stamp, args, width: sharp })
  }, [near, thumbs, method, stamp, args.join(), sharp])
  return <canvas ref={canvas} aria-hidden style={{ width, height: Math.round((width * size[1]) / size[0]) }} />
}

export function Pattern({ model: { session, state }, master, layout, width }: { model: Model; master: number; layout?: number; width: number }) {
  const { revision, size } = state.view
  return <Thumb thumbs={thumbsOf(session)} wanted={{ method: 'pattern', args: [master, layout], stamp: `${master}:${layout ?? '-'}:${revision}` }} width={width} size={size} />
}
