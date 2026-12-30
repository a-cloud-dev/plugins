import { useCall, useEffect, useState, useT, useVisit, type Act, type Json, type useSurface } from '@a-cloud/ui'
import { get, post } from '../generated.ts'

type Props = { file: string; surface: ReturnType<typeof useSurface>; act: Act; isReady: boolean; onTurn: () => void }
type Kept = { id: string; message: string }

export async function isThere(call: ReturnType<typeof useCall>, file: string): Promise<boolean> {
  const { errors } = await call('post', post(`/edit/${file}/seen`))
  return Object.keys(errors).length === 0
}

export function useAgain({ file, surface, act, isReady, onTurn }: Props) {
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const [carried, setCarried] = useState<readonly string[]>([])
  const [upload, setUpload] = useState<string | null>(null)
  const [asked, setAsked] = useState(0)
  const [kept, setKept] = useState<Kept | null>(null)
  useEffect(() => {
    if (isReady && carried.length > 0) surface.send('carried', [...carried])
  }, [isReady, carried])
  const reopen = async (left: Json) => {
    const closed = () => act.say(t('again.closed'))
    if (!(await isThere(call, file))) return closed()
    const errors = await visit('get', get(`/edit/${file}`))
    if (Object.keys(errors).length > 0) return closed()
    setCarried((held) => (typeof left === 'string' && !held.includes(left) ? [...held, left] : held))
    onTurn()
  }
  const keep = async (sent: string, folder: string | null) => {
    setUpload(null)
    const { data } = await call('post', post('/bring'), { folder }, { files: [sent] })
    if (typeof data === 'string') {
      setCarried([])
      surface.send('kept')
      const message = t('again.kept')
      act.say(message)
      return setKept({ id: data, message })
    }
    if (folder !== null) act.say(t('folder.refused'))
    setAsked((before) => before + 1)
    setUpload(sent)
  }
  const hear = (type: string, data: Json): boolean => {
    if (type === 'again') void reopen(data)
    else if (type === 'carried') setCarried([])
    else if (type === 'stopped') carried.length > 0 && surface.send('carried', [...carried])
    else if (type === 'copy' && typeof data === 'string') void keep(data, null)
    else return false
    return true
  }
  return {
    hear,
    asked,
    isCarrying: carried.length > 0,
    isAsking: upload !== null,
    choose: (folder: string) => void (upload !== null && keep(upload, folder)),
    leave: () => setUpload(null),
    open: kept !== null && kept.message === act.message ? () => void visit('get', get(`/edit/${kept.id}`)) : null,
  }
}
