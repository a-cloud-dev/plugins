import { useCall, useState, useT, useVisit } from '@a-cloud/ui'
import { get, post } from '../generated.ts'

export const WAYS = [
  { id: 'blank', icon: 'plus' },
  { id: 'files', icon: 'folder' },
  { id: 'device', icon: 'upload' },
] as const

export const TEMPLATES = ['retro', 'plan', 'kanban', 'week', 'mind', 'flow'] as const
export type Template = (typeof TEMPLATES)[number]
export type Way = (typeof WAYS)[number]['id']
export type Upload = { id: string; name: string }
type Made = { path: '/bring' | '/new'; data: Record<string, string>; files: string[]; template?: Template }
type Asking = { what: 'file' } | { what: 'device' } | { what: 'folder'; made: Made } | null

export const wayOf = (id: string): Way => WAYS.find((way) => way.id === id)?.id ?? 'blank'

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
    if (typeof data === 'string') return void visit('get', get(made.template ? `/edit/${data}/as/${made.template}` : `/edit/${data}`))
    if (folder !== null) setTold(t('folder.refused'))
    setAsked((before) => before + 1)
    setAsking({ what: 'folder', made })
  }
  const begin = (way: Way) => {
    if (way === 'blank') return void make({ path: '/new', data: { name: t('new.name') }, files: [] }, null)
    setAsking({ what: way === 'device' ? 'device' : 'file' })
  }
  const fill = (template: Template) => void make({ path: '/new', data: { name: t(`template.${template}`) }, files: [], template }, null)
  const take = ([first]: readonly Upload[]) => {
    if (!first) return
    if (!first.name.toLowerCase().endsWith('.excalidraw')) return setTold(t('bring.wrong'))
    void make({ path: '/bring', data: {}, files: [first.id] }, null)
  }
  const choose = async (chosen: string) => {
    if (asking?.what === 'folder') return make(asking.made, chosen)
    setAsking(null)
    setTold(null)
    const errors = await visit('post', post('/open'), { file: chosen })
    if (Object.keys(errors).length > 0) setTold(t('bring.wrong'))
  }
  return { asking, asked, told, begin, fill, take, choose, leave: () => setAsking(null) }
}
