import { Dialog, Toast, useState } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { usePlural, useText } from './model.ts'
import { outcome, useBulk, type Total } from './moving.ts'
import type { IssueRow, Status } from './types.ts'
import { reopened, undoOf, type Step } from './undo.ts'

type Said = { message: string; undo: Step[] | null }
type Asked = { finished: number; all: number; go: () => void }

export type Changing = { running: string | null; run: (steps: Step[], issues: readonly IssueRow[], without?: number) => Promise<void> }

export function useChanging(statuses: readonly Status[], onChanged: () => void) {
  const t = useText()
  const plural = usePlural()
  const bulk = useBulk()
  const [running, setRunning] = useState<string | null>(null)
  const [said, setSaid] = useState<Said | null>(null)
  const [asked, setAsked] = useState<Asked | null>(null)
  const say = (message: string, undo: Step[] | null = null) => setSaid({ message, undo })
  const send = async (steps: Step[], without: number): Promise<(Total & { stayed: number }) | string> => {
    const all = steps.reduce((sum, { ids }) => sum + ids.length, without)
    const total: Total & { stayed: number } = { changed: 0, failed: without, stayed: 0 }
    for (const { ids, change, given } of steps) {
      const result = await bulk(ids, given ? { ...change, given } : change, (count) => setRunning(t('prj.bulk.running', { done: total.changed + total.failed + total.stayed + count, total: all })))
      if (typeof result === 'string') return result
      total.changed += result.changed
      total.failed += result.failed
      total.stayed += result.stayed ?? 0
      total.reason ??= result.reason
    }
    return total
  }
  const during = async (steps: Step[], without: number) => {
    setSaid(null)
    const result = await send(steps, without)
    setRunning(null)
    return result
  }
  const undone = (result: Total & { stayed: number }): string => {
    const stayed = result.stayed > 0 ? plural('prj.bulk.stayed', result.stayed, { changed: result.changed }) : ''
    return [stayed, result.failed > 0 ? outcome(t, result) : ''].filter(Boolean).join('. ') || t('prj.bulk.undone')
  }
  const change = async (steps: Step[], issues: readonly IssueRow[], without: number) => {
    const undo = undoOf(steps, issues, statuses)
    const result = await during(steps, without)
    if (typeof result === 'string') say(result)
    else say(result.failed > 0 ? outcome(t, result) : steps.some(({ change }) => change.delete) ? plural('prj.bulk.deleted', result.changed) : plural('prj.bulk.changed', result.changed), result.changed > 0 ? undo : null)
    onChanged()
  }
  const run: Changing['run'] = async (steps, issues, without = 0) => {
    const go = () => change(steps, issues, without)
    const finished = reopened(steps, issues, statuses)
    if (finished === 0) return go()
    setAsked({ finished, all: steps.reduce((sum, { ids }) => sum + ids.length, 0), go: () => {
      setAsked(null)
      void go()
    } })
  }
  const takeBack = async (steps: Step[]) => {
    const result = await during(steps, 0)
    say(typeof result === 'string' ? result : undone(result))
    onChanged()
  }
  const undo = said?.undo ?? null
  const toast = said === null ? null : <Toast message={said.message} {...(undo ? { action: t('prj.bulk.undo'), onAction: () => void takeBack(undo) } : {})} />
  const question = asked === null ? null : (
    <Dialog title={t('prj.bulk.reopen')} description={plural('prj.bulk.reopenHint', asked.finished, { all: asked.all })} open onClose={() => setAsked(null)}>
      <Buttons label={t('prj.bulk.reopenNow')} onYes={asked.go} onClose={() => setAsked(null)} />
    </Dialog>
  )
  return { changing: { running, run }, say, hush: () => setSaid(null), toast: <>{question}{toast}</> }
}
