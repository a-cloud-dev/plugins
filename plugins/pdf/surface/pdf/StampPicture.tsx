import { useEffect, useRef } from 'react'
import type { OwnStamp } from './stamps.ts'

const HIGH = 24
const WIDE = 150

export function StampPicture({ own }: { own: OwnStamp }) {
  const canvas = useRef<HTMLCanvasElement>(null)
  const by = Math.min(HIGH / own.height, WIDE / own.width)
  useEffect(() => {
    let gone = false
    void createImageBitmap(new Blob([own.bytes])).then(
      (picture) => {
        const held = canvas.current
        if (!gone && held) {
          held.width = picture.width
          held.height = picture.height
          held.getContext('2d')?.drawImage(picture, 0, 0)
        }
        picture.close()
      },
      () => undefined,
    )
    return () => void (gone = true)
  }, [own])
  return <canvas ref={canvas} aria-hidden style={{ width: own.width * by, height: own.height * by }} />
}
