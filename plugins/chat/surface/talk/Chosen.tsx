import { useEffect, useState } from 'react'
import { useLink } from './context.ts'
import { Icon, Tool } from './icons.tsx'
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
    if (ids.includes(id)) set({ inThread, ids: ids.filter((one) => one !== id) })
    else if (ids.length < MOST) set({ inThread, ids: [...ids, id] })
    else tell('say', t('choose.most').replace('{count}', String(MOST)))
  }
  return { of: (inThread: boolean) => (now?.inThread === inThread ? now.ids : null), pick, end }
}

export function ChosenBar({ ids, messages, onEnd }: { ids: string[]; messages: MessageView[]; onEnd: () => void }) {
  const { t, wish, tell } = useLink()
  const found = messages.filter((message) => ids.includes(message.id))
  const isNone = found.length === 0
  const copy = () => {
    void navigator.clipboard.writeText(found.map((message) => `${message.name}: ${message.text || (message.file?.name ?? '')}`).join('\n')).then(() => tell('say', t('message.copied')))
    onEnd()
  }
  const forward = () => {
    wish('forward', found)
    onEnd()
  }
  return (
    <div className="chosen-bar" role="toolbar" aria-label={t('choose.do')}>
      <Tool icon="close" label={t('choose.end')} onPress={onEnd} />
      <span role="status">{t('choose.count').replace('{count}', String(found.length))}</span>
      <button type="button" className="button" disabled={isNone} onClick={copy}>{t('message.copy')}</button>
      <button type="button" className="button strong" disabled={isNone} onClick={forward}><Icon name="forward" /> {t('forward')}</button>
    </div>
  )
}
