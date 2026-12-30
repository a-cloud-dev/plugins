import { FilePicker, Notice, useEffect, useRemember, useState, useT } from '@a-cloud/ui'
import { post, type MessageView } from '../generated.ts'
import type { Act } from '../shared/act.ts'

const SHOWN_MS = 10_000

type Kept = { id: string; name: string; folder: string; way: string }

export function Keeping({ message, act, onClose }: { message: MessageView; act: Act; onClose: () => void }) {
  const t = useT()
  const [folder, setFolder] = useRemember('', 'keptIn')
  const [isPicking, setPicking] = useState(folder === '')
  const [kept, setKept] = useState<Kept | null>(null)
  const keep = async (into: string) => {
    setPicking(false)
    const { ok, value, reason } = await act.ask<Kept>(post('/files/keep'), { event: message.id, folder: into })
    if (ok && value) {
      setFolder(into)
      return setKept(value)
    }
    act.say(reason)
    if (reason !== t('problem.folder')) return onClose()
    setPicking(true)
  }
  useEffect(() => {
    if (folder !== '') void keep(folder)
  }, [])
  useEffect(() => {
    if (kept === null || isPicking) return
    const timer = setTimeout(onClose, SHOWN_MS)
    return () => clearTimeout(timer)
  }, [kept, isPicking])
  const choose = (action: string) => {
    if (action === 'elsewhere') return setPicking(true)
    onClose()
  }
  return (
    <>
      <FilePicker label={t('keep.where')} kind="folder" write="needed" open={isPicking} onClose={() => (kept ? setPicking(false) : onClose())} onChoose={({ id }) => void keep(String(id))} />
      {kept && !isPicking ? (
        <Notice
          title={t('keep.done')}
          text={t('keep.into').replace('{name}', kept.name).replace('{folder}', kept.folder)}
          actions={[...(kept.way === '' ? [] : [{ id: 'open', label: t('keep.open'), tone: 'primary' as const, to: kept.way }]), { id: 'elsewhere', label: t('keep.elsewhere') }]}
          onAction={choose}
          onClose={onClose}
        />
      ) : null}
    </>
  )
}
