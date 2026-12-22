import { call } from '@/http/client'
import type { FileEntry } from '@/types/api'
import { acquireLock, openCollabStream, releaseLock, replayCheckpoint } from '@/http/collabStream'
import type { Transport } from './types'

export const httpTransport: Transport = {
  open: openCollabStream,
  post: (url, body) => call<unknown>('post', url, body),
  revision: async (fileId) => (await call<FileEntry>('get', `/files/${fileId}`)).etag,
  checkpoint: replayCheckpoint,
  lock: { acquire: acquireLock, release: releaseLock },
}
