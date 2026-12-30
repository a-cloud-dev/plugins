import { useEffect, useEffectEvent, useRef, useState, type KeyboardEvent, type MouseEvent } from 'react'
import { useWords } from '../core/words.ts'
import { Key } from '../ui/Key.tsx'
import type { Link } from './links.ts'
import type { Page } from './pages.ts'
import { Sheet } from './Sheet.tsx'
import { turnedTo } from './turning.ts'

const BACK = 0.25

type Props = { pages: readonly Page[]; page: number; onPage: (page: number) => void; onFollow: (link: Link) => void; onEnd: () => void }

export function Shown({ pages, page, onPage, onFollow, onEnd }: Props) {
  const say = useWords()
  const box = useRef<HTMLDivElement>(null)
  const [room, setRoom] = useState({ width: 0, height: 0 })
  const end = useEffectEvent(onEnd)
  useEffect(() => {
    const stage = box.current
    if (!stage) return undefined
    const watch = new ResizeObserver(([entry]) => entry && setRoom({ width: entry.contentRect.width, height: entry.contentRect.height }))
    watch.observe(stage)
    stage.focus()
    const left = () => document.fullscreenElement === null && end()
    document.addEventListener('fullscreenchange', left)
    void stage.requestFullscreen?.().catch(() => undefined)
    return () => {
      watch.disconnect()
      document.removeEventListener('fullscreenchange', left)
      if (document.fullscreenElement === stage) void document.exitFullscreen().catch(() => undefined)
    }
  }, [])
  const at = Math.min(page, pages.length)
  const press = (event: KeyboardEvent) => {
    if (event.key === 'Escape') return onEnd()
    if (event.ctrlKey || event.metaKey || event.altKey) return
    if (event.target instanceof HTMLButtonElement && [' ', 'Enter'].includes(event.key)) return
    const next = turnedTo(event.key, at, pages.length)
    if (next === null) return
    event.preventDefault()
    onPage(next)
  }
  const click = (event: MouseEvent) => {
    if (event.target instanceof Element && event.target.closest('button')) return
    onPage(turnedTo(event.clientX < room.width * BACK ? 'ArrowLeft' : 'ArrowRight', at, pages.length) ?? at)
  }
  return (
    <div ref={box} className="shown" role="dialog" aria-label={say(['Presentation', 'Präsentation'])} tabIndex={-1} onKeyDown={press} onClick={click}>
      {pages.map((one, index) => {
        const number = index + 1
        if (room.width === 0 || Math.abs(number - at) > 1) return null
        const scale = Math.min(room.width / one.width, room.height / one.height)
        return (
          <div key={number} className="slide" inert={number !== at} data-shown={number === at}>
            <Sheet page={one} number={number} scale={scale} isNear spots={[]} onPress={() => undefined} onFollow={onFollow} />
          </div>
        )
      })}
      <p className="sr" role="status">{`${at} / ${pages.length}`}</p>
      <div className="leave">
        <Key icon="close" words={['End the presentation', 'Präsentation beenden']} onPress={onEnd} />
      </div>
    </div>
  )
}
