import type { Thrown, TrashPage } from '@/host/api'
import { call } from '@/host/link'

export const trashApi = {
  page: (before: number | null) => call<TrashPage>('get', before === null ? '/trash' : `/trash?before=${before}`),
  drop: (id: Thrown['id'] | null) => call<void>('delete', id === null ? '/trash' : `/trash/${id}`),
}
