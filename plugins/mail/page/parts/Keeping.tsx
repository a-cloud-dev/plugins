import { FilePicker, Notice, useEffect, useRemember, useState, useT } from '@a-cloud/ui'
import { post } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import { fill, portions } from '../shared/format.ts'
import type { KeptFiles } from '../shared/types.ts'

const SHOWN_MS = 10_000
const AT_ONCE = 20

type Props = { message: string; files: number[]; teller: Teller; onClose: () => void }

export function Keeping({ message, files, teller, onClose }: Props) {
  const t = useT()
  const [folder, setFolder] = useRemember('', 'keptIn')
  const [isPicking, setPicking] = useState(folder === '')
  const [kept, setKept] = useState<KeptFiles | null>(null)
  const keep = async (into: string) => {
    setPicking(false)
    let last: KeptFiles | null = null
    let count = 0
    for (const some of files.length === 0 ? [[]] : portions(files, AT_ONCE)) {
      const done = await teller.ask<KeptFiles>('post', post('/keep'), { message, files: some, folder: into })
      if (done === null) break
      last = done
      count += done.count
    }
    if (last === null) {
      if (folder === '') return onClose()
      setFolder('')
      return setPicking(true)
    }
    setFolder(into)
    setKept({ ...last, count })
  }
  useEffect(() => {
    if (folder !== '') void keep(folder)
  }, [])
  useEffect(() => {
    if (kept === null || isPicking) return
    const timer = setTimeout(onClose, SHOWN_MS)
    return () => clearTimeout(timer)
  }, [kept, isPicking])
  const wanted = Math.max(files.length, 1)
  const words = kept && (kept.count < wanted ? 'keep.some' : wanted > 1 ? 'keep.all' : 'keep.into')
  return (
    <>
      <FilePicker label={t('keep.where')} kind="folder" write="needed" open={isPicking} onClose={() => (kept ? setPicking(false) : onClose())} onChoose={({ id }) => void keep(String(id))} />
      {kept && words && !isPicking ? (
        <Notice
          title={t('keep.done')}
          text={fill(t(words), { name: kept.name, folder: kept.folder, n: String(kept.count), all: String(wanted) })}
          actions={[...(kept.way === '' ? [] : [{ id: 'open', label: t('keep.open'), tone: 'primary' as const, to: kept.way }]), { id: 'elsewhere', label: t('keep.elsewhere') }]}
          onAction={(action) => (action === 'elsewhere' ? setPicking(true) : onClose())}
          onClose={onClose}
        />
      ) : null}
    </>
  )
}
