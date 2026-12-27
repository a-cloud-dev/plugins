import { Toast, useState } from '@a-cloud/ui'
import { usePlural, useText } from './model.ts'
import { outcome, useBulk, type Total } from './moving.ts'
import type { IssueRow } from './types.ts'
import { undoOf, type Step } from './undo.ts'

type Said = { message: string; undo: Step[] | null }

export type Changing = { running: string | null; run: (steps: Step[], issues: readonly IssueRow[], without?: number) => Promise<void> }

export function useChanging(onChanged: () => void) {
  const t = useText()
  const plural = usePlural()
  const bulk = useBulk()
  const [running, setRunning] = useState<string | null>(null)
  const [said, setSaid] = useState<Said | null>(null)
  const say = (message: string, undo: Step[] | null = null) => setSaid({ message, undo })
  const send = async (steps: Step[], without: number): Promise<Total | string> => {
    const all = steps.reduce((sum, { ids }) => sum + ids.length, without)
    const total: Total = { changed: 0, failed: without }
    for (const { ids, change } of steps) {
      const result = await bulk(ids, change, (count) => setRunning(t('prj.bulk.running', { done: total.changed + total.failed + count, total: all })))
      if (typeof result === 'string') return result
      total.changed += result.changed
      total.failed += result.failed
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
  const run: Changing['run'] = async (steps, issues, without = 0) => {
    const undo = undoOf(steps, issues)
    const result = await during(steps, without)
    if (typeof result === 'string') say(result)
    else say(result.failed > 0 ? outcome(t, result) : steps.some(({ change }) => change.delete) ? plural('prj.bulk.deleted', result.changed) : plural('prj.bulk.changed', result.changed), result.changed > 0 ? undo : null)
    onChanged()
  }
  const takeBack = async (steps: Step[]) => {
    const result = await during(steps, 0)
    say(typeof result === 'string' ? result : result.failed === 0 ? t('prj.bulk.undone') : outcome(t, result))
    onChanged()
  }
  const undo = said?.undo ?? null
  const toast = said === null ? null : <Toast message={said.message} {...(undo ? { action: t('prj.bulk.undo'), onAction: () => void takeBack(undo) } : {})} />
  return { changing: { running, run }, say, hush: () => setSaid(null), toast }
}
