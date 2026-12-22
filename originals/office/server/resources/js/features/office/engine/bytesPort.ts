import { BytesFailure, getBytes, putBytes } from '@/http/bytes'
import type { AdoptedBase } from '@/types/api'
import type { OfficePort, SaveOutcome } from '../port/types'

export type BytesChange = { bytes: () => Promise<Uint8Array<ArrayBuffer>> }

function outcomeOf(cause: unknown): SaveOutcome {
  const status = cause instanceof BytesFailure ? cause.status : 0
  if (status === 409) return { kind: 'conflict' }
  if (status === 423) return { kind: 'blocked', reason: 'locked' }
  if (status === 403) return { kind: 'blocked', reason: 'viewer' }
  if (status === 413) return { kind: 'blocked', reason: 'too_large' }
  if (status === 422) return { kind: 'blocked', reason: 'rejected' }
  return { kind: 'failed' }
}

export type SaveLink = {
  connection: () => string | null
  begin: () => void
  done: (base: AdoptedBase | null, revision: string | null) => void
}

export const NO_LINK: SaveLink = { connection: () => null, begin: () => undefined, done: () => undefined }

export class LinkSlot {
  private target: SaveLink = NO_LINK
  attach(target: SaveLink): void {
    this.target = target
  }
  link: SaveLink = {
    connection: () => this.target.connection(),
    begin: () => this.target.begin(),
    done: (base, revision) => this.target.done(base, revision),
  }
}

function savedOf(text: string): { revision: string; adopted: AdoptedBase | null } {
  const saved: { revision: string; adopted?: AdoptedBase } = JSON.parse(text)
  return { revision: saved.revision, adopted: saved.adopted ?? null }
}

export function createBytesPort(fileId: number, link: SaveLink = NO_LINK): OfficePort<Uint8Array, BytesChange> {
  return {
    loadModel: () => getBytes(`/files/${fileId}/content`),
    save: async ({ revision, change, isCheckpoint }) => {
      link.begin()
      const connection = link.connection()
      try {
        const url = `/office/${fileId}/bytes?revision=${encodeURIComponent(revision)}&checkpoint=${isCheckpoint ? 1 : 0}${connection === null ? '' : `&connection=${encodeURIComponent(connection)}`}`
        const body = new Blob([await change.bytes()])
        const saved = savedOf(await putBytes(url, body))
        link.done(saved.adopted, saved.revision)
        return { kind: 'saved', revision: saved.revision }
      } catch (cause) {
        link.done(null, null)
        return outcomeOf(cause)
      }
    },
  }
}
