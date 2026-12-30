import { Text } from '@codemirror/state'
import type { Entry } from './given.ts'

const AGAIN_MS = 10_000

type Read = (blob: string) => Promise<ArrayBuffer>

export const isHidden = ({ kind, blob }: Entry): boolean => kind === 'linked' && blob === null

const plainName = (path: string): string => path.slice(path.lastIndexOf('/') + 1).replace(/\.\w+$/, '')

export function hiddenIn(message: string, entries: readonly Entry[]): Entry | undefined {
  if (!/not found|cannot find|unable to load/i.test(message)) return undefined
  return entries.find((entry) => isHidden(entry) && message.includes(plainName(entry.path)))
}

function wordsOf(bytes: ArrayBuffer): string {
  try {
    return new TextDecoder('utf-8', { fatal: true }).decode(bytes)
  } catch {
    return new TextDecoder('windows-1252').decode(bytes)
  }
}

export class LinkedTexts {
  private readonly held = new Map<string, Text | null>()

  constructor(
    private readonly read: Read,
    private readonly onRead: () => void,
  ) {}

  ahead(entries: readonly Entry[]): void {
    for (const entry of entries) this.get(entry)
  }

  get({ kind, path, blob }: Entry): Text | undefined {
    if (kind !== 'linked' || !blob || !path.toLowerCase().endsWith('.bib')) return undefined
    if (!this.held.has(blob)) void this.fetch(blob)
    return this.held.get(blob) ?? undefined
  }

  private async fetch(blob: string): Promise<void> {
    this.held.set(blob, null)
    try {
      this.held.set(blob, Text.of(wordsOf(await this.read(blob)).split(/\r\n?|\n/)))
      this.onRead()
    } catch {
      setTimeout(() => this.held.delete(blob), AGAIN_MS)
    }
  }
}
