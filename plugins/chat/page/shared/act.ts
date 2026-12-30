import { useCall, useState, useT, useVisit, type Json } from '@a-cloud/ui'
import { post, type DeletePath, type PostPath } from '../generated.ts'

export type Outcome = { event: string | null; go: string | null; note: string | null; events?: string[] }
type Result<T> = { ok: boolean; value: T | undefined; reason: string }

export type Act = {
  ask: <T extends Json>(path: PostPath, input?: object, files?: string[]) => Promise<Result<T>>
  run: (path: PostPath, input?: object, done?: string) => Promise<boolean>
  drop: (path: DeletePath, done?: string) => Promise<boolean>
  go: (path: string) => void
  say: (message: string, undo?: () => void) => void
  undo: (() => void) | null
  message: string
  count: number
}

export const newKey = (): string => `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 12)}`

export const KNOWN = ['empty', 'key', 'nobody', 'past', 'state', 'searchMore', 'searchLate', 'unknownPerson', 'tooLong', 'tooLarge', 'command', 'name', 'tooMany', 'address', 'time', 'lastOwner', 'meetingCode', 'noCalendar', 'noMeeting', 'level', 'media', 'gone', 'shut', 'poll', 'pollClosed', 'channelName', 'tagName', 'tagTaken', 'folderTaken', 'sealedPair', 'sealedAway', 'folder']

export const problemKey = (reason: string): string => (KNOWN.some((name) => reason === `problem.${name}`) ? reason : 'problem.failed')

export function useAct(): Act {
  const call = useCall()
  const visit = useVisit()
  const t = useT()
  const [told, tell] = useState<{ message: string; count: number; undo: (() => void) | null }>({ message: '', count: 0, undo: null })
  const say: Act['say'] = (message, undo) => tell((before) => ({ message, count: before.count + 1, undo: undo ?? null }))

  const ask: Act['ask'] = async <T extends Json>(path: PostPath, input: object = {}, files: string[] = []) => {
    const { data, errors } = await call('post', path, input, files.length > 0 ? { files } : {})
    const [failure] = Object.values(errors)
    return { ok: failure === undefined, value: data as T | undefined, reason: failure === undefined ? '' : t(problemKey(failure)) }
  }

  const run: Act['run'] = async (path, input, done = '') => {
    const { ok, reason } = await ask(path, input)
    if (!ok || done !== '') say(ok ? done : reason)
    return ok
  }

  const drop: Act['drop'] = async (path, done = '') => {
    const [failure] = Object.values((await call('delete', path)).errors)
    if (failure !== undefined || done !== '') say(failure === undefined ? done : t(problemKey(failure)))
    return failure === undefined
  }

  return { ask, run, drop, say, go: (path) => void visit('get', path), message: told.message, undo: told.undo, count: told.count }
}

export async function talkTo(act: Act, person: string): Promise<void> {
  const { ok, value, reason } = await act.ask<Outcome>(post('/talk'), { people: [person], key: newKey() })
  if (!ok) act.say(reason)
  else if (value?.go) act.go(value.go)
}
