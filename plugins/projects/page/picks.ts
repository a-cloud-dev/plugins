import { useCall, useEffect, useState } from '@a-cloud/ui'
import { get } from './generated.ts'

export type Picks = { labels: string[]; parents: { id: number; key: string; summary: string }[] }

const NONE: Picks = { labels: [], parents: [] }

export function usePicks(issue: number, wanted: boolean): Picks {
  const call = useCall()
  const [picks, setPicks] = useState(NONE)
  useEffect(() => {
    if (wanted) void call('get', get(`/issues/${issue}/picks`)).then(({ data }) => { if (data !== undefined) setPicks(data as Picks) })
  }, [issue, wanted])
  return picks
}
