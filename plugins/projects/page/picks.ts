import { useCall, useEffect, useState } from '@a-cloud/ui'
import { get } from './generated.ts'
import type { Known } from './suggest.ts'

export type Epic = { id: number; key: string; summary: string }

export type Named = { id: number; name: string }

export type Picks = { labels: string[]; parents: Epic[]; teams: Named[] }

const NONE: Picks = { labels: [], parents: [], teams: [] }

export function usePicks(issue: number, wanted: boolean): Picks {
  const call = useCall()
  const [picks, setPicks] = useState(NONE)
  useEffect(() => {
    if (wanted) void call('get', get(`/issues/${issue}/picks`)).then(({ data }) => { if (data !== undefined) setPicks(data as Picks) })
  }, [issue, wanted])
  return picks
}

export function useEpics(wanted: boolean): Epic[] {
  const call = useCall()
  const [epics, setEpics] = useState<Epic[]>([])
  useEffect(() => {
    if (wanted) void call('get', get('/epics')).then(({ data }) => { if (data !== undefined) setEpics(data as Epic[]) })
  }, [wanted])
  return epics
}

export function useTeams(): Named[] {
  const call = useCall()
  const [teams, setTeams] = useState<Named[]>([])
  useEffect(() => {
    void call('get', get('/teams')).then(({ data }) => { if (Array.isArray(data)) setTeams(data as Named[]) })
  }, [])
  return teams
}

export function useKnown(project: string, wanted: boolean): Known | undefined {
  const call = useCall()
  const [known, setKnown] = useState<Known | undefined>(undefined)
  useEffect(() => {
    if (wanted) void call('get', get(`/words?project=${project}` as '/words')).then(({ data }) => { if (data !== undefined) setKnown(data as Known) })
  }, [project, wanted])
  return known
}
