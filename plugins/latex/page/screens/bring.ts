import { useCall, useVisit, type useSurface } from '@a-cloud/ui'
import { get, post } from '../generated.ts'
import { fields } from './coding.ts'
import { freshIn } from './heard.ts'
import { whole } from './whole.ts'

type Way = 'files' | 'from-files' | 'zotero'

export function useBring(id: string, surface: ReturnType<typeof useSurface>) {
  const call = useCall()
  const visit = useVisit()
  return async (way: Way, wish: Record<string, string>, files: string[] = [], hear: (data: unknown) => void = () => {}): Promise<Record<string, string>> => {
    const { errors, data } = await call('post', post(`/projects/${id}/${way}`), wish, { files })
    if (Object.keys(errors).length > 0) return errors
    await visit('get', get(`/projects/${id}`), {}, { only: ['entries'], background: true })
    hear(data)
    const fresh = freshIn(way === 'zotero' ? fields(data).fresh : data)
    const texts = await Promise.all(fresh.map(({ content }) => whole(call, (part) => `/projects/${id}/contents/${content}/${part}`)))
    const wrong = texts.find((one) => Object.keys(one.errors).length > 0)
    if (wrong) return wrong.errors
    if (fresh.length > 0) surface.send('fresh', fresh.map((one, at) => ({ id: one.id, body: texts[at]?.text ?? '' })))
    return errors
  }
}
