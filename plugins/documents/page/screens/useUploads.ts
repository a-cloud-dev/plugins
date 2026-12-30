import { useFormat, useState, useT, useVisit } from '@a-cloud/ui'
import { get, post, type Shelf } from '../generated.ts'
import type { Browsing } from './useShelf.ts'
import { queryOf } from './wanted.ts'

export const FILES = 'application/pdf,.pdf,image/jpeg,image/png,image/tiff,image/webp,.docx,.xlsx,.pptx,.odt,.ods,.odp'

type Brought = { asks: boolean; added: number; refused: { name: string; why: 'kind' | 'failed' }[] }
export type Upload = { id: string; name: string }
export type Uploads = ReturnType<typeof useUploads>

export function useUploads({ desk, wanted }: Shelf, { act }: Browsing) {
  const t = useT()
  const { fill } = useFormat()
  const visit = useVisit()
  const [held, setHeld] = useState<readonly Upload[]>([])
  const [isAsking, setAsking] = useState(false)
  const [isShooting, setShooting] = useState(false)

  const said = ({ added, refused }: Brought): string => {
    const names = (why: string) => refused.filter((one) => one.why === why).map(({ name }) => name).join(', ')
    const [kind, failed] = [names('kind'), names('failed')]
    return [added > 0 ? fill('upload.done', { count: added }) : '', kind ? fill('upload.kind', { names: kind }) : '', failed ? fill('upload.failed', { names: failed }) : ''].filter(Boolean).join(' ')
  }
  const refresh = () => visit('get', get('/'), queryOf(wanted), { background: true })
  const send = async (files: readonly Upload[]) => {
    const brought = await act.ask<Brought>('post', post('/brought'), {}, { files: files.map(({ id }) => id) })
    if (!brought) return
    if (brought.asks) return hold(files)
    act.say(said(brought))
    if (brought.added > 0) setShooting(false)
    await refresh()
  }
  const hold = (files: readonly Upload[]) => {
    setHeld(files)
    setAsking(true)
  }
  const take = (files: readonly Upload[]) => (desk === null ? hold(files) : void send(files))
  const choose = async (folder: string, mayWrite: boolean) => {
    setAsking(false)
    if (!mayWrite) return act.say(t('desk.locked'))
    const name = await act.ask<string>('post', post('/desk'), { folder })
    if (name === undefined) return
    act.say(fill('desk.chosen', { name }))
    setHeld([])
    await (held.length > 0 ? send(held) : refresh())
  }
  const leave = () => {
    setAsking(false)
    setHeld([])
  }
  return { take, isShooting, shoot: () => setShooting(true), stop: () => setShooting(false), isAsking, ask: () => hold([]), choose, leave }
}
