import type { Thrown, TrashPage } from '@/host/api'
import { call } from '@/host/link'
import { anything, having } from '@/host/shape'

export const trashApi = {
  page: (before: number | null) => call('get', before === null ? '/trash' : `/trash?before=${before}`, having<TrashPage>('thrown')),
  restore: (id: Thrown['id']) => call('post', `/trash/${id}/restore`, anything),
  drop: (id: Thrown['id'] | null) => call('delete', id === null ? '/trash' : `/trash/${id}`, anything),
}
