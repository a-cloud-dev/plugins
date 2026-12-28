import { selectionBar, type SurfaceBar } from '@a-cloud/ui/surface'
import { useEffect, useRef, useState } from 'react'
import { useCopy, useLink } from './context.ts'
import type { MessageView } from './link.ts'

const MOST = 20

type Choosing = { inThread: boolean; ids: string[] } | null

export function useChoosing() {
  const { data, t, tell } = useLink()
  const [now, set] = useState<Choosing>(null)
  const isOn = now !== null
  const end = () => set(null)
  useEffect(() => {
    if (!isOn) return
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') end()
    }
    addEventListener('keydown', onKey)
    return () => removeEventListener('keydown', onKey)
  }, [isOn])
  useEffect(end, [data.room, data.thread?.root])
  const pick = (id: string, inThread: boolean) => {
    const ids = now?.inThread === inThread ? now.ids : []
    const rest = ids.filter((one) => one !== id)
    if (ids.includes(id)) set(rest.length === 0 ? null : { inThread, ids: rest })
    else if (ids.length < MOST) set({ inThread, ids: [...ids, id] })
    else tell('say', t('choose.most').replace('{count}', String(MOST)))
  }
  return { of: (inThread: boolean) => (now?.inThread === inThread ? now.ids : null), pick, end }
}

export function ChosenBar({ ids, messages, onEnd }: { ids: string[]; messages: MessageView[]; onEnd: () => void }) {
  const { t, wish } = useLink()
  const toClipboard = useCopy()
  const found = messages.filter((message) => ids.includes(message.id))
  const copy = () => {
    toClipboard(found.map((message) => `${message.name}: ${message.text || (message.file?.name ?? '')}`).join('\n'))
    onEnd()
  }
  const forward = () => {
    wish('forward', found)
    onEnd()
  }
  const act = (id: string) => (id === 'forward' ? forward() : copy())
  const bar: SurfaceBar = { count: found.length, actions: [{ id: 'forward', label: t('forward'), icon: 'forward', keys: 'f' }, { id: 'copy', label: t('message.copy'), icon: 'copy', keys: 'c' }], onPress: act, onClear: onEnd }
  return <Bar bar={bar} />
}

function Bar({ bar }: { bar: SurfaceBar }) {
  const { around } = useLink()
  const place = useRef<HTMLDivElement>(null)
  const drawn = useRef<ReturnType<typeof selectionBar> | null>(null)
  useEffect(() => {
    if (!place.current) return
    const made = selectionBar(around, place.current, bar)
    drawn.current = made
    return made.remove
  }, [around])
  useEffect(() => drawn.current?.update(bar))
  return <div ref={place} className="chosen-bar" />
}
