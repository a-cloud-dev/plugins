import { useCall, useEffect, useState } from '@a-cloud/ui'

export type FileRow = { id: string; name: string; version: string }

function rowOf(value: unknown): FileRow[] {
  if (typeof value !== 'object' || value === null || !('id' in value) || !('name' in value) || !('version' in value)) return []
  const { id, name, version } = value
  return typeof id === 'string' && typeof name === 'string' && typeof version === 'string' ? [{ id, name, version }] : []
}

export function useRows(ids: readonly string[]): ReadonlyMap<string, FileRow> {
  const call = useCall()
  const [rows, setRows] = useState<ReadonlyMap<string, FileRow>>(new Map())
  const asked = ids.join(' ')
  useEffect(() => {
    if (asked === '') return
    let isGone = false
    void call('post', '/files/rows', { ids: asked.split(' ') }).then(({ data }) => {
      if (!isGone && Array.isArray(data)) setRows(new Map(data.flatMap(rowOf).map((row) => [row.id, row])))
    })
    return () => {
      isGone = true
    }
  }, [asked])
  return rows
}
