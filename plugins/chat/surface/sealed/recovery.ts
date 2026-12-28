import type { Keys, Made } from './keys.ts'
import { Refused, type Post } from './post.ts'

const DEFAULT = 'm.secret_storage.default_key'
const SECRETS = ['m.cross_signing.master', 'm.cross_signing.self_signing', 'm.cross_signing.user_signing', 'm.megolm_backup.v1']

const noteAt = (person: string, kind: string): string => `user/${person}/account_data/${kind}`

type Version = { version: string }

export async function isSaved(post: Post, person: string): Promise<boolean> {
  const { status } = await post.tries('GET', noteAt(person, DEFAULT))
  if (status !== 200 && status !== 404) throw new Refused(`refused${status}`)
  return status === 200
}

export async function backsUp(post: Post, keys: Keys): Promise<void> {
  for (;;) {
    const letter: unknown = JSON.parse(await keys.backsUp())
    if (letter === null) return
    await post.sends(keys, JSON.stringify([letter]))
  }
}

export async function begins(post: Post, keys: Keys, { backup }: Made): Promise<void> {
  const about = await post.wants<Version>('POST', 'room_keys/version', backup)
  await keys.beginsBackup(about.version)
}

export async function saves(post: Post, keys: Keys, person: string, { notes }: Made): Promise<void> {
  await backsUp(post, keys)
  const kinds = Object.keys(notes).filter((kind) => kind !== DEFAULT)
  for (const kind of [...kinds, DEFAULT]) await post.wants('PUT', noteAt(person, kind), notes[kind])
}

async function notesOf(post: Post, person: string): Promise<Record<string, unknown>> {
  const first = await post.wants<{ key: string }>('GET', noteAt(person, DEFAULT))
  const notes: Record<string, unknown> = { [DEFAULT]: first }
  for (const kind of [`m.secret_storage.key.${first.key}`, ...SECRETS]) notes[kind] = await post.wants('GET', noteAt(person, kind))
  return notes
}

export async function takesBack(post: Post, keys: Keys): Promise<void> {
  const about = await post.wants<Version>('GET', 'room_keys/version')
  const kept = await post.wants('GET', `room_keys/keys?version=${about.version}`)
  await keys.takesBack(about.version, JSON.stringify(about), JSON.stringify(kept))
}

export async function comesBack(post: Post, keys: Keys, person: string, typed: string): Promise<void> {
  await post.sends(keys, await keys.comesBack(typed, JSON.stringify(await notesOf(post, person))))
  await takesBack(post, keys)
}
