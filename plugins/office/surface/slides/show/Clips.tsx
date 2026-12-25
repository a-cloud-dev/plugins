import { useEffect, useRef, useState } from 'react'
import type { SlidesSession } from '../session.ts'
import type { Place } from '../types.ts'

type Clip = { id: number; place: Place; type: string; held: boolean; clip: { video: boolean; autoplay: boolean; loopPlay: boolean; rewind: boolean; hideWhileNotPlaying: boolean; fullScreen: boolean; volume: number; trimStartMs: number; trimEndMs: number; fadeInMs: number; fadeOutMs: number } }

function Player({ session, item, size }: { session: SlidesSession; item: Clip; size: readonly [number, number] }) {
  const player = useRef<HTMLVideoElement>(null)
  const [address, setAddress] = useState<string | null>(null)
  const { place, clip } = item
  useEffect(() => {
    let made: string | null = null
    let left = false
    void session.engine.call<Uint8Array<ArrayBuffer> | undefined>('clip', item.id).then((bytes) => {
      if (!bytes || left) return
      made = URL.createObjectURL(new Blob([bytes], { type: item.type }))
      setAddress(made)
    })
    return () => {
      left = true
      if (made) URL.revokeObjectURL(made)
    }
  }, [session, item.id])
  const timed = () => {
    const now = player.current
    if (!now) return
    const [start, end] = [clip.trimStartMs / 1000, now.duration - clip.trimEndMs / 1000]
    if (clip.trimEndMs && now.currentTime >= end) {
      now.currentTime = start
      if (!clip.loopPlay) now.pause()
    }
    const into = clip.fadeInMs ? Math.min(1, ((now.currentTime - start) * 1000) / clip.fadeInMs) : 1
    const out = clip.fadeOutMs ? Math.min(1, ((end - now.currentTime) * 1000) / clip.fadeOutMs) : 1
    now.volume = Math.max(0, Math.min(1, clip.volume * Math.min(into, out)))
  }
  if (!address) return null
  const style = { left: `${(place.x / size[0]) * 100}%`, top: `${(place.y / size[1]) * 100}%`, width: `${(place.w / size[0]) * 100}%`, height: `${(place.h / size[1]) * 100}%` }
  return (
    <video
      ref={player}
      className={clip.video ? 'clip' : 'clip sound'}
      style={clip.fullScreen && clip.video ? { inset: 0, width: '100%', height: '100%' } : style}
      src={address}
      controls
      playsInline
      autoPlay={clip.autoplay}
      loop={clip.loopPlay && !clip.trimEndMs}
      onLoadedMetadata={(event) => {
        event.currentTarget.volume = Math.min(1, clip.volume)
        event.currentTarget.currentTime = clip.trimStartMs / 1000
      }}
      onTimeUpdate={timed}
      onEnded={(event) => clip.rewind && (event.currentTarget.currentTime = clip.trimStartMs / 1000)}
      onPointerDown={(event) => event.stopPropagation()}
      onClick={(event) => event.stopPropagation()}
    />
  )
}

export function Clips({ session, slide, id }: { session: SlidesSession; slide: number; id: number }) {
  const [clips, setClips] = useState<readonly Clip[]>([])
  const { size } = session.store.get().view
  useEffect(() => {
    setClips([])
    void session.engine.call<readonly Clip[] | null>('clips', slide).then((list) => setClips((list ?? []).filter(({ held, clip }) => held && !(clip.hideWhileNotPlaying && !clip.autoplay))))
  }, [session, id])
  return clips.map((item) => <Player key={`${id}:${item.id}`} session={session} item={item} size={size} />)
}
