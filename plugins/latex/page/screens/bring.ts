import { useCall, useVisit, type useSurface } from '@a-cloud/ui'
import { get, post } from '../generated.ts'

type Way = 'files' | 'from-files'

export function useBring(id: string, surface: ReturnType<typeof useSurface>) {
  const call = useCall()
  const visit = useVisit()
  return async (way: Way, wish: Record<string, string>, files: string[] = []): Promise<Record<string, string>> => {
    const { errors, data } = await call('post', post(`/projects/${id}/${way}`), wish, { files })
    if (Object.keys(errors).length > 0) return errors
    await visit('get', get(`/projects/${id}`), {}, { only: ['entries'], background: true })
    if (Array.isArray(data) && data.length > 0) surface.send('fresh', data)
    return errors
  }
}
