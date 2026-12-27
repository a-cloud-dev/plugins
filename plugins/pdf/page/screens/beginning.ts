import { useCall, useState, useT, useVisit } from '@a-cloud/ui'
import { get, post } from '../generated.ts'

export const PDF = 'application/pdf'

export const WAYS = [
  { id: 'files', icon: 'folder', tone: 'red' },
  { id: 'device', icon: 'upload', tone: 'blue' },
  { id: 'combine', icon: 'copy', tone: 'green' },
  { id: 'scan', icon: 'search', tone: 'orange' },
  { id: 'blank', icon: 'page', tone: 'violet' },
] as const

export type Way = (typeof WAYS)[number]['id']
export type Upload = { id: string; name: string }

type Made = { path: '/bring' | '/new'; data: Record<string, string>; files: string[]; tool?: 'combine' }
type Asking = { what: 'file'; way: 'files' | 'combine' | 'scan' } | { what: 'device' } | { what: 'folder'; made: Made } | null

export function useBeginning() {
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const [asking, setAsking] = useState<Asking>(null)
  const [asked, setAsked] = useState(0)
  const [told, setTold] = useState<string | null>(null)
  const make = async (made: Made, folder: string | null) => {
    setAsking(null)
    setTold(null)
    const { data } = await call('post', post(made.path), { ...made.data, folder }, made.files.length > 0 ? { files: made.files } : {})
    if (typeof data === 'string') return void visit('get', get(`/edit/${data}`), made.tool && { tool: made.tool })
    if (folder !== null) setTold(t('folder.refused'))
    setAsked((before) => before + 1)
    setAsking({ what: 'folder', made })
  }
  const begin = (way: Way) => {
    if (way === 'blank') return void make({ path: '/new', data: { name: t('blank.name') }, files: [] }, null)
    setAsking(way === 'device' ? { what: 'device' } : { what: 'file', way })
  }
  const take = ([first]: readonly Upload[]) => {
    if (!first) return
    if (!first.name.toLowerCase().endsWith('.pdf')) return setTold(t('bring.wrong'))
    void make({ path: '/bring', data: {}, files: [first.id] }, null)
  }
  const choose = (chosen: string) => {
    if (asking?.what === 'folder') return void make(asking.made, chosen)
    if (asking?.what !== 'file') return
    if (asking.way === 'combine') return void make({ path: '/new', data: { name: t('combine.name'), from: chosen }, files: [], tool: 'combine' }, null)
    setAsking(null)
    void visit('post', post('/open'), { file: chosen, ...(asking.way === 'scan' ? { tool: 'scan' } : {}) })
  }
  return { asking, asked, told, begin, take, choose, leave: () => setAsking(null), fail: () => setTold(t('bring.failed')) }
}
