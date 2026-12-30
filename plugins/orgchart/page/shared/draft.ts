import type { Card, Patch, Sitting } from './types.ts'

export type Draft = { title: string; department: string; place: string; lead: number; second: number; deputy: number; roles: string; holders: Sitting[] }

export function draftOf(card: Card | undefined, lead?: { id: number; department: string }): Draft {
  return {
    title: card?.title ?? '',
    department: card?.department ?? lead?.department ?? '',
    place: card?.place ?? '',
    lead: card?.lead?.seat ?? lead?.id ?? 0,
    second: card?.second?.seat ?? 0,
    deputy: card?.deputy?.seat ?? 0,
    roles: card?.roles.join(', ') ?? '',
    holders: card?.holders ?? [],
  }
}

export function patchOf(start: Draft, draft: Draft): Patch {
  const isNew = start.title === '' && start.holders.length === 0
  const patch: Patch = {}
  for (const field of ['title', 'department', 'place'] as const) if (draft[field] !== start[field] || (isNew && draft[field] !== '')) patch[field] = draft[field]
  for (const field of ['lead', 'second', 'deputy'] as const) if (draft[field] !== start[field] || (isNew && draft[field] !== 0)) patch[field] = draft[field]
  if (draft.roles !== start.roles) patch.roles = draft.roles.split(',').map((role) => role.trim()).filter(Boolean)
  if (JSON.stringify(draft.holders) !== JSON.stringify(start.holders)) patch.holders = draft.holders
  return patch
}
