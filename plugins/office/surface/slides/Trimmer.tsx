import { Pause, Play } from 'lucide-react'
import { useEffect, useRef, useState, type KeyboardEvent, type PointerEvent } from 'react'
import { useWords, type Words } from '../core/words.ts'
import { Amount } from '../ui/Amount.tsx'
import { toShown } from '../ui/units.ts'
import type { SlidesSession } from './session.ts'
import { useClip } from './show/useClip.ts'

export type Cut = { start: number; end: number }

const LEAST_LEFT = 0.1
const STEP = 0.1
const WIDE_STEP = 1

const KEYS: Readonly<Record<string, number>> = { ArrowLeft: -STEP, ArrowDown: -STEP, ArrowRight: STEP, ArrowUp: STEP, PageDown: -WIDE_STEP, PageUp: WIDE_STEP }

const MARKS: readonly (readonly [keyof Cut, Words])[] = [
  ['start', ['Start time', 'Startzeit']],
  ['end', ['End time', 'Endzeit']],
]

type Props = { session: SlidesSession; clip: { id: number; type: string; video: boolean; length: number }; cut: Cut; onChange: (cut: Cut) => void }

export function Trimmer({ session, clip, cut, onChange }: Props) {
  const say = useWords()
  const player = useRef<HTMLVideoElement>(null)
  const track = useRef<HTMLDivElement>(null)
  const [length, setLength] = useState(clip.length)
  const [at, setAt] = useState(cut.start)
  const [playing, setPlaying] = useState(false)
  const address = useClip(session, clip.id, clip.type)
  const times = { start: cut.start, end: Math.max(cut.start, length - cut.end) }
  const show = (seconds: number) => {
    setAt(seconds)
    if (player.current) player.current.currentTime = seconds
  }
  const put = (mark: keyof Cut, seconds: number) => {
    const to = Math.round((mark === 'start' ? Math.max(0, Math.min(seconds, times.end - LEAST_LEFT)) : Math.min(length, Math.max(seconds, times.start + LEAST_LEFT))) * 1000) / 1000
    player.current?.pause()
    show(to)
    onChange(mark === 'start' ? { ...cut, start: to } : { ...cut, end: Math.max(0, length - to) })
  }
  const pull = (mark: keyof Cut) => (event: PointerEvent) => {
    const frame = track.current?.getBoundingClientRect()
    if (frame && event.currentTarget.hasPointerCapture(event.pointerId)) put(mark, ((event.clientX - frame.left) / frame.width) * length)
  }
  const nudge = (mark: keyof Cut) => (event: KeyboardEvent) => {
    const to = event.key === 'Home' ? 0 : event.key === 'End' ? length : times[mark] + (KEYS[event.key] ?? NaN)
    if (Number.isNaN(to)) return
    event.preventDefault()
    put(mark, to)
  }
  const toggle = () => {
    const now = player.current
    if (!now) return
    if (!now.paused) return now.pause()
    if (now.currentTime < times.start || now.currentTime >= times.end - LEAST_LEFT) now.currentTime = times.start
    void now.play()
  }
  useEffect(() => {
    if (!playing) return
    const step = () => {
      const now = player.current
      if (!now) return
      if (now.currentTime >= times.end) now.pause()
      setAt(Math.min(now.currentTime, times.end))
      frame = requestAnimationFrame(step)
    }
    let frame = requestAnimationFrame(step)
    return () => cancelAnimationFrame(frame)
  }, [playing, times.end])
  const part = (seconds: number) => `${length ? (seconds / length) * 100 : 0}%`
  return (
    <div className="trimmer">
      {address ? <video ref={player} src={address} hidden={!clip.video} playsInline preload="auto" onLoadedMetadata={({ currentTarget }) => (Number.isFinite(currentTarget.duration) && setLength(currentTarget.duration), (currentTarget.currentTime = cut.start))} onPlay={() => setPlaying(true)} onPause={() => setPlaying(false)} /> : null}
      <div className="reel">
        <button type="button" className="control small" disabled={!address} aria-label={say(playing ? ['Pause', 'Anhalten'] : ['Play', 'Abspielen'])} onClick={toggle}>
          {playing ? <Pause size={18} aria-hidden /> : <Play size={18} aria-hidden />}
        </button>
        <div ref={track} className="track">
          <b style={{ left: part(times.start), right: part(length - times.end) }} />
          <u style={{ left: part(at) }} />
          {length > 0
            ? MARKS.map(([mark, words]) => (
                <i key={mark} className={`cut-${mark}`} role="slider" tabIndex={0} aria-label={say(words)} aria-valuemin={0} aria-valuemax={length} aria-valuenow={times[mark]} aria-valuetext={`${toShown(times[mark], 'seconds')} s`} style={{ left: part(times[mark]) }} onPointerDown={(event) => (event.currentTarget.setPointerCapture(event.pointerId), event.currentTarget.focus())} onPointerMove={pull(mark)} onKeyDown={nudge(mark)} />
              ))
            : null}
        </div>
      </div>
      <div className="times">
        {MARKS.map(([mark, words]) => (
          <Amount key={mark} words={words} value={times[mark]} unit="seconds" step={STEP} least={0} onChoose={(seconds) => put(mark, seconds)} />
        ))}
        <span className="soft">{say([`Length ${toShown(times.end - times.start, 'seconds')} s`, `Dauer ${toShown(times.end - times.start, 'seconds')} s`])}</span>
      </div>
    </div>
  )
}
