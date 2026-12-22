import type { Focus } from '@/types/api'
import type { Transport } from './types'

export function postFocus(transport: Transport, fileId: number, connection: string, focus: Focus | null): void {
  void transport.post(`/editing/${fileId}/presence`, { connection, focus }).catch(() => undefined)
}
