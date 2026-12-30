import { useCall, useEffect, useState } from '@a-cloud/ui'

export type Rows = { address: string; names: ReadonlyMap<string, string> }

const NONE: Rows = { address: '', names: new Map() }

function nameOf(value: unknown): [string, string][] {
  if (typeof value !== 'object' || value === null || !('id' in value) || !('name' in value)) return []
  const { id, name } = value
  return typeof id === 'string' && typeof name === 'string' ? [[id, name]] : []
}

export function useRows(ids: readonly string[]): Rows {
  const call = useCall()
  const [rows, setRows] = useState<Rows>(NONE)
  const asked = ids.join(' ')
  useEffect(() => {
    if (asked === '') return
    let isGone = false
    void call('post', '/files/rows', { ids: asked.split(' ') }).then(({ data }) => {
      if (isGone || typeof data !== 'object' || data === null || !('address' in data) || !('files' in data)) return
      const { address, files } = data
      if (typeof address === 'string' && Array.isArray(files)) setRows({ address, names: new Map(files.flatMap(nameOf)) })
    })
    return () => {
      isGone = true
    }
  }, [asked])
  return rows
}
