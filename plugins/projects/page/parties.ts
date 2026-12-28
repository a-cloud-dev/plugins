import { useFound, useRef } from '@a-cloud/ui'
import { useOneCall } from './act.ts'
import type { GetPath } from './generated.ts'
import type { Candidates, Person } from './types.ts'

type Party = { userId: string | null; groupId: string | null }

const MOST_FOUND = 20
const EVERYONE = 'everyone'
const GROUP = 'group:'
const USER = 'user:'

export const MOST_SHOWN = 200

export const keyOf = ({ userId, groupId }: Party) => (userId !== null ? USER + userId : groupId !== null ? GROUP + groupId : EVERYONE)

export const granteeOf = (key: string) => (key.startsWith(GROUP) ? { groupId: key.slice(GROUP.length) } : { userId: key.slice(USER.length) })

const isPeople = (value: unknown): value is Person[] => Array.isArray(value) && value.every((one) => typeof one?.id === 'string' && typeof one.name === 'string')

const isCandidates = (value: unknown): value is Candidates => typeof value === 'object' && value !== null && 'people' in value && 'groups' in value && isPeople(value.people) && isPeople(value.groups)

export function useParties(path: GetPath, onAnswer: (errors: Record<string, string>) => void) {
  const call = useOneCall()
  const newest = useRef('')
  return useFound(async (query: string) => {
    newest.current = query
    const { data, errors } = await call('get', `${path}?q=${encodeURIComponent(query)}`)
    if (newest.current === query) onAnswer(errors)
    if (!isCandidates(data)) return undefined
    const people = data.people.map(({ id, name }) => ({ id: USER + id, title: name }))
    const groups = data.groups.map(({ id, name }) => ({ id: GROUP + id, title: name, group: true }))
    return { query, people: [...people, ...groups].slice(0, MOST_FOUND) }
  })
}
