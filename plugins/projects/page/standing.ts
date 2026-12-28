import { useRef } from '@a-cloud/ui'
import type { Found, IssueRow } from './types.ts'

const MOST_KEPT = 50

export function standing(order: readonly number[], kept: readonly number[], { page, staying = [] }: Pick<Found, 'page' | 'staying'>): IssueRow[] {
  const isHeld = ({ id }: IssueRow) => kept.includes(id) && order.includes(id)
  const all = [...page.issues, ...staying]
  const held = all.filter(isHeld).sort((a, b) => order.indexOf(a.id) - order.indexOf(b.id))
  return held.reduce((rows, issue) => rows.toSpliced(order.indexOf(issue.id), 0, issue), all.filter((issue) => !isHeld(issue)))
}

type Held = { given: Found; found: Found; place: string; order: number[]; before: Map<number, IssueRow>; issues: IssueRow[]; waiting: Set<number> }

const placeOf = ({ q, offset }: Found) => `${offset}:${q}`

function next(found: Found, last: Held | null): Held {
  const kept = found.kept ?? []
  const isSame = last !== null && last.place === placeOf(found)
  if (isSame && [...last.waiting].some((id) => !kept.includes(id))) return { ...last, given: found }
  const isKept = isSame && kept.length > 0
  const issues = standing(isKept ? last.order : [], kept, found)
  return { given: found, found, place: placeOf(found), order: issues.map(({ id }) => id), before: isKept ? last.before : new Map(), issues, waiting: new Set() }
}

export function useStanding(given: Found) {
  const held = useRef<Held | null>(null)
  if (held.current?.given !== given) held.current = next(given, held.current)
  const { found, issues, before, waiting } = held.current
  const kept = found.kept ?? []
  const wait = (issue: IssueRow) => {
    if (!before.has(issue.id)) before.set(issue.id, issue)
    waiting.add(issue.id)
  }
  const keeping = (ids: readonly number[]): readonly number[] => [...new Set([...(held.current?.found.kept ?? []), ...(held.current?.waiting ?? []), ...ids])].slice(-MOST_KEPT)
  const goOn = () => held.current?.waiting.clear()
  const grouped = issues.map((issue) => (kept.includes(issue.id) ? (before.get(issue.id) ?? issue) : issue))
  return { found, issues, grouped, wait, keeping, goOn }
}
