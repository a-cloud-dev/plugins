import { useRef } from '@a-cloud/ui'
import { BESIDE, useTurn } from './act.ts'
import type { listAddress } from './address.ts'
import type { Editing } from './cell-choices.ts'
import { stepOf, writtenIn } from './cell-edit.ts'
import { useChanging } from './changing.tsx'
import { useText } from './model.ts'
import { useStanding } from './standing.ts'
import type { Found, IssueRow } from './types.ts'
import type { Step } from './undo.ts'

type Asked = Parameters<typeof listAddress>[1]
type ListProps = { addressOf: (asked: Asked) => ReturnType<typeof listAddress>; isBeside: boolean; given: Found; selected: string | undefined; editing: Omit<Editing, 'offers'>; onTogether: () => void }

function useOpened(selected: string | undefined) {
  const opened = useRef({ selected, issue: selected })
  if (opened.current.selected !== selected) opened.current = { selected, issue: selected }
  return { now: () => opened.current.issue, set: (issue: string) => { opened.current = { selected, issue } } }
}

export function useListChanges({ addressOf, isBeside, given, selected, editing: { config, mayEdit }, onTogether }: ListProps) {
  const t = useText()
  const visit = useTurn()
  const { found, issues, grouped, wait, keeping, goOn } = useStanding(given)
  const { q, offset, kept, offers = [] } = found
  const seen = useRef(new Map<number, IssueRow>())
  for (const issue of issues) seen.current.set(issue.id, issue)
  const opened = useOpened(selected)
  const latest = useRef(given)
  latest.current = given
  const go = (asked: Asked) => visit('get', addressOf({ q, ...asked }))
  const open = (issue: string) => {
    opened.set(issue)
    void visit('get', addressOf({ q, offset, keep: kept, issue }), undefined, isBeside ? BESIDE : undefined)
  }
  const isThere = (id: number, status: number) => seen.current.get(id)?.statusId === status || offers.some((offer) => offer.issues.includes(id) && offer.to.includes(status))
  const isOpen = ({ ids, change: { statusId } }: Step) => statusId === undefined || ids.some((id) => isThere(id, statusId))
  const { changing, say, toast } = useChanging((steps) => {
    const isInPlace = steps.every(({ inPlace }) => inPlace)
    if (!isInPlace) onTogether()
    if (latest.current.q !== q || latest.current.offset !== offset) return goOn()
    void go({ offset, issue: opened.now(), keep: isInPlace ? keeping(steps.flatMap(({ ids }) => ids)) : [] }).then(goOn)
  }, isOpen)
  const save = (issue: IssueRow, column: string, text: string) => {
    if (!mayEdit(issue) || text === writtenIn(issue, column, t)) return
    const step = stepOf(issue, column, text, config)
    if (step === null) return say(t('prj.list.untyped'))
    wait(issue)
    void changing.run([step], issues)
  }
  return { found, issues, grouped, seen: seen.current, go, open, save, changing, toast }
}
