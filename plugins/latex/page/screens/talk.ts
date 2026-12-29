import { useCall, useSurface, useT, useVisit } from '@a-cloud/ui'
import { get, post, put, remove } from '../generated.ts'
import { noteIn, pastIn } from './heard.ts'

type Surface = ReturnType<typeof useSurface>
type Told = Parameters<Surface['send']>[1]
type Address = Parameters<typeof get>[0]

export function useTalk(id: string, tell: (wrong: string) => void, surface: Surface) {
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const answer = (key: string, errors: Record<string, string>, data: Told = null) => {
    const wrong = Object.values(errors)[0]
    if (wrong !== undefined) tell(wrong.startsWith('failed') ? t('refused') : wrong)
    surface.send('answer', { key, done: wrong === undefined, data })
  }
  const remark = async (data: unknown) => {
    const { key, act, remark: one, body } = noteIn(data)
    const at = `/projects/${id}/remarks` as const
    const more = { only: ['remarks'] }
    if (act === 'add') answer(key, await visit('post', post(at), body, more))
    if (act === 'change') answer(key, await visit('put', put(`${at}/${one}`), body, more))
    if (act === 'delete') answer(key, await visit('delete', remove(`${at}/${one}`), {}, more))
  }
  const past = async (data: unknown) => {
    const { key, act, version, path, before, own, label } = pastIn(data)
    const at = `/projects/${id}/versions` as const
    const read = async (address: Address, query: Record<string, string>) => {
      const found = await call('get', get(address), query)
      answer(key, found.errors, found.data)
    }
    if (act === 'list') await read(at, before > 0 ? { before: String(before) } : {})
    if (act === 'changes') await read(`${at}/${version}/changes`, { own: String(own) })
    if (act === 'text') await read(`${at}/${version}/text`, { path })
    if (act === 'label') answer(key, await visit('post', post(at), { label, ...(version ? { version: Number(version) } : {}) }, { only: [] }))
    if (act === 'restore') answer(key, await visit('post', post(`/projects/${id}/restore`), { version: Number(version), ...(path ? { path } : {}) }))
  }
  return { remark, past }
}
