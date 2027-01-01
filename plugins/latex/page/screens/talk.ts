import { useCall, useSurface, useT, useVisit } from '@a-cloud/ui'
import { get, post, put, remove } from '../generated.ts'
import { noteIn, packedIn, pastIn, pictureIn, sourceIn } from './heard.ts'
import { whole } from './whole.ts'

const BUSY = 'busy'

type Surface = ReturnType<typeof useSurface>
type Told = Parameters<Surface['send']>[1]
type Address = Parameters<typeof get>[0]

export function useTalk(id: string, tell: (wrong: string) => void, surface: Surface) {
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const answer = (key: string, errors: Record<string, string>, data: Told = null) => {
    const wrong = Object.values(errors)[0]
    if (wrong !== undefined && wrong !== BUSY) tell(wrong.startsWith('failed') ? t('refused') : wrong)
    surface.send('answer', { key, done: wrong === undefined, data: wrong === BUSY ? BUSY : data })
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
    const { key, act, version, path, before, own, label, text, after, more, anyway, named } = pastIn(data)
    const at = `/projects/${id}/versions` as const
    const read = async (address: Address, query: Record<string, string>) => {
      const found = await call('get', get(address), query)
      answer(key, found.errors, found.data)
    }
    if (act === 'list') await read(at, { named: String(named), ...(before > 0 ? { before: String(before) } : {}) })
    if (act === 'files') {
      const wrong = await visit('get', get(`/projects/${id}`), { past: version }, { only: ['past'], background: true })
      if (Object.keys(wrong).length > 0) answer(key, wrong)
      else await read(`${at}/${version}`, {})
    }
    if (act === 'changes') await read(`${at}/${version}/changes`, { own: String(own) })
    if (act === 'text') {
      const found = await whole(call, () => `${at}/${version}/text`, { path })
      answer(key, found.errors, found.text)
    }
    if (act === 'label') answer(key, await visit('post', post(at), { label, ...(version ? { version: Number(version) } : {}) }, { only: [] }))
    if (act === 'restore') answer(key, await visit('post', post(`/projects/${id}/restore`), { version: Number(version), anyway, ...(path ? { path } : {}) }))
    if (act === 'keep') {
      const found = await call('post', post(`/projects/${id}/keep`), { anyway })
      answer(key, found.errors)
    }
    if (act === 'bring') {
      const found = await call('post', post(`/projects/${id}/entries/${version}/bring`))
      answer(key, found.errors)
    }
    if (act === 'left') {
      const found = await call('post', post(`/projects/${id}/late`), { path, text, more, ...(after ? { after: Number(after) } : {}) })
      answer(key, found.errors, found.data)
    }
  }
  const readers = async (data: unknown) => {
    const found = await call('get', get(`/projects/${id}/people`))
    answer(noteIn(data).key, found.errors, found.data)
  }
  const picture = async (data: unknown) => {
    const { key, folder, upload } = pictureIn(data)
    const found = await call('post', post(`/projects/${id}/pictures`), { folder }, { files: [upload] })
    if (Object.keys(found.errors).length === 0) await visit('get', get(`/projects/${id}`), {}, { only: ['entries'], background: true })
    answer(key, found.errors, found.data)
  }
  const unpack = async (data: unknown) => {
    const { key, id: entry } = packedIn(data)
    const found = await call('get', get(`/projects/${id}/zip/${entry}`))
    answer(key, found.errors, found.data)
  }
  const unpacked = async (data: unknown) => {
    const { key, id: entry, away } = packedIn(data)
    const found = await call('post', post(`/projects/${id}/zip/${entry}`), { on: away })
    await visit('get', get(`/projects/${id}`), {}, { only: ['entries', 'main', 'program'] })
    answer(key, found.errors)
  }
  const source = async (data: unknown) => {
    const { key, doi } = sourceIn(data)
    const found = await call('get', get(`/projects/${id}/doi`), { q: doi })
    answer(key, found.errors, found.data)
  }
  const sources = async (data: unknown) => {
    const { key, typed } = sourceIn(data)
    const found = await call('get', get(`/projects/${id}/sources`), { q: typed })
    surface.send('answer', { key, done: Object.keys(found.errors).length === 0, data: found.data ?? null })
  }
  return { remark, past, readers, picture, unpack, unpacked, source, sources }
}
