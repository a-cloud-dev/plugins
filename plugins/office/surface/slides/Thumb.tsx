import { useEffect, useRef, useState } from 'react'
import type { Thumbs, Wanted } from './thumbs.ts'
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
