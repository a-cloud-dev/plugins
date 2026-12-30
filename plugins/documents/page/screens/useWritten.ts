import { useEffect, useState } from '@a-cloud/ui'
import { get, type Row } from '../generated.ts'
import type { Browsing } from './useShelf.ts'

export type Leaf = { number: number; text: string }
type Written = { of: string; pages: Leaf[] }

export function useWritten(row: Row, { act }: Browsing): Leaf[] | null {
  const [written, setWritten] = useState<Written | null>(null)
  const of = `${row.id} ${row.version} ${row.state}`
  const isWords = row.look === 'words'
  useEffect(() => {
    if (!isWords) return
    let isWanted = true
    void act.ask<{ pages: Leaf[] }>('get', get(`/documents/${row.id}/text`), { from: '0' }).then((read) => {
      if (isWanted) setWritten({ of, pages: read?.pages ?? [] })
    })
    return () => {
      isWanted = false
    }
  }, [of, isWords])
  return isWords && written?.of === of ? written.pages.map(({ number, text }) => ({ number, text })) : null
}
