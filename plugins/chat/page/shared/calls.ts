import type { CallLine } from '../generated.ts'

export const WAYS = ['in', 'out', 'missed'] as const
const MOST_OFTEN = 6

export function oftenOf(calls: CallLine[]): CallLine[] {
  const counts = new Map<string, number>()
  for (const call of calls) counts.set(call.room, (counts.get(call.room) ?? 0) + 1)
  const firsts = calls.filter((call, at) => calls.findIndex((one) => one.room === call.room) === at)
  return firsts.sort((one, other) => (counts.get(other.room) ?? 0) - (counts.get(one.room) ?? 0)).slice(0, MOST_OFTEN)
}

export type Run = { call: CallLine; times: number }

export function runsOf(calls: CallLine[]): Run[] {
  return calls.reduce<Run[]>((runs, call) => {
    const last = runs.at(-1)
    const isSame = last !== undefined && last.call.room === call.room && last.call.way === call.way && !last.call.live && !call.live
    if (isSame) last.times += 1
    else runs.push({ call, times: 1 })
    return runs
  }, [])
}
