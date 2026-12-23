import { useEffect, useRef, useState } from 'react'
import { useHost, useSession } from './host.ts'

export function Thumb({ page, width }: { page: number; width: number }) {
  const { session } = useHost()
  const canvas = useRef<HTMLCanvasElement>(null)
  const [seen, setSeen] = useState(false)
  const sheet = useSession((state) => state.view.pages[page])
  const stamp = useSession(() => session.stampOf(page))
  useEffect(() => {
    if (!canvas.current) return
    const watch = new IntersectionObserver((entries) => setSeen(entries.at(-1)?.isIntersecting === true), { rootMargin: '200px' })
    watch.observe(canvas.current)
    return () => watch.disconnect()
  }, [])
  const wide = sheet?.width ?? 595
  useEffect(() => {
    if (!seen) return
    const owner = `thumb${page}.${width}`
    session.painter.ask(owner, { page, scale: (width * devicePixelRatio) / wide, region: null, stamp }, 1000 + page, (picture) => {
      if (!canvas.current) return
      canvas.current.width = picture.width
      canvas.current.height = picture.height
      canvas.current.getContext('2d')?.drawImage(picture, 0, 0)
    })
    return () => session.painter.drop(owner)
  }, [session, page, wide, width, stamp, seen])
  return <canvas ref={canvas} className="thumb" aria-hidden style={{ width, height: Math.round((width * (sheet?.height ?? 842)) / wide) }} />
}
