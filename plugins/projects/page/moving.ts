import { useCall } from '@a-cloud/ui'
import { useRefusal } from './act.ts'
import { post } from './generated.ts'

export type Change = { statusId?: number; sprintId?: number | null; addLabel?: string; removeLabel?: string; watch?: boolean; project?: string; delete?: boolean; place?: 'top' | 'bottom'; beforeId?: number; afterId?: number; patch?: { typeId?: number; componentIds?: number[]; priority?: number; assigneeId?: string | null; archived?: boolean; versionIds?: number[]; securityId?: number | null } }

export type Total = { changed: number; failed: number }

const AT_ONCE = 25

export function portions(ids: readonly number[], fromEnd: boolean): number[][] {
  const count = Math.ceil(ids.length / AT_ONCE)
  const parts = Array.from({ length: count }, (_, at) => ids.slice(at * AT_ONCE, (at + 1) * AT_ONCE))
  return fromEnd ? parts.reverse() : parts
}

export function useBulk() {
  const call = useCall()
  const refusal = useRefusal()
  return async (ids: readonly number[], change: Change, onStep?: (done: number) => void): Promise<Total | string> => {
    const total = { changed: 0, failed: 0 }
    for (const part of portions(ids, change.place === 'top' || change.afterId !== undefined)) {
      onStep?.(total.changed + total.failed)
      const { data, errors } = await call('post', post('/bulk'), { bulk: { ids: part, ...change } })
      const result = data as Total | undefined
      if (!result) return refusal(errors) ?? ''
      total.changed += result.changed
      total.failed += result.failed
    }
    return total
  }
}
