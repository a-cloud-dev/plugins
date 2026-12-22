import type { Transport } from './types'

type Position = { epoch: number; upToSeq: number }

export async function storeCheckpoint(transport: Transport, fileId: number, position: Position, known: string): Promise<{ revision: string; upToSeq: number }> {
  const send = transport.checkpoint
  if (!send) throw new Error('This transport cannot store checkpoints')
  const fresh = await transport.revision?.(fileId)
  return send(fileId, { ...position, revision: fresh ?? known })
}
