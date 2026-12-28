import { useCall } from '@a-cloud/ui'
import { useRefusal } from './act.ts'
import { post } from './generated.ts'
import { useText } from './model.ts'
import type { OwnValue } from './own-field.tsx'

export type Change = { statusId?: number; sprintId?: number | null; addLabel?: string; removeLabel?: string; watch?: boolean; project?: string; delete?: boolean; place?: 'top' | 'bottom'; beforeId?: number; afterId?: number; patch?: { typeId?: number; componentIds?: number[]; priority?: number; assigneeId?: string | null; archived?: boolean; versionIds?: number[]; affectedIds?: number[]; resolution?: string; securityId?: number | null; teamId?: number | null; dueDate?: string | null; startDate?: string | null; points?: number | null; labels?: string[]; values?: Record<string, OwnValue> } }

export type Total = { changed: number; failed: number; stayed?: number; reason?: string | null }

const AT_ONCE = 25

function portions(ids: readonly number[], fromEnd: boolean): number[][] {
  const count = Math.ceil(ids.length / AT_ONCE)
  const parts = Array.from({ length: count }, (_, at) => ids.slice(at * AT_ONCE, (at + 1) * AT_ONCE))
  return fromEnd ? parts.reverse() : parts
}

export function outcome(t: ReturnType<typeof useText>, { changed, failed, reason }: Total): string {
  const said = t('prj.bulk.done', { changed, failed })
  return failed > 0 && reason ? `${said}. ${reason}` : said
}

export function useBulk() {
  const call = useCall()
  const refusal = useRefusal()
  return async (ids: readonly number[], change: Change & { given?: Change }, onStep?: (done: number) => void): Promise<Total | string> => {
    const total: Total & { stayed: number } = { changed: 0, failed: 0, stayed: 0 }
    for (const part of portions(ids, change.place === 'top' || change.afterId !== undefined)) {
      onStep?.(total.changed + total.failed + total.stayed)
      const { data, errors } = await call('post', post('/bulk'), { bulk: { ids: part, ...change } })
      const result = data as Total | undefined
      if (!result) return refusal(errors) ?? ''
      total.changed += result.changed
      total.failed += result.failed
      total.stayed += result.stayed ?? 0
      total.reason ??= result.reason
    }
    return total
  }
}
