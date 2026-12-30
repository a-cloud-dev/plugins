import { useT, useVisit } from '@a-cloud/ui'
import { post, type FilesView, type MessageView, type Talk } from '../generated.ts'
import { newKey, type Act, type Outcome } from '../shared/act.ts'
import { useOpen } from '../shared/closed.ts'
import { pathOf } from '../shared/rooms.ts'
import type { Linked } from './Linking.tsx'
import { MOST_BYTES } from '../shared/sizes.ts'

type Asked = Record<string, string | number | null>
type Upload = { id: string; size: number }

export function useFiles({ frame, room, list }: Pick<Talk, 'frame' | 'room' | 'list'>, { folder, sort, down, skip }: FilesView, act: Act) {
  const t = useT()
  const visit = useVisit()
  const { state, isOpen: opens } = useOpen(frame)
  const isKnown = state === 'known'
  const isOpen = opens(room)
  const at = `/c/${room.id}` as const
  const here = { list, panel: 'files', folder, sort, down: String(down), skip: skip || null }
  const show = (next: Asked) => void visit('get', pathOf(room.id, { ...here, skip: null, ...next }), undefined, { background: true })
  const save = async ({ file }: MessageView) => {
    if (file === null) return
    if (file.size > MOST_BYTES) return act.say(t('problem.tooLarge'))
    const name = `d:${file.address}`
    const errors = await visit('get', pathOf(room.id, { ...here, file: file.address }), undefined, { background: true, download: name })
    if (Object.keys(errors).length > 0) act.say(t('file.waits'))
  }
  const send = async (files: string[], linked: Linked) => {
    const { ok, value, reason } = await act.ask<Outcome>(post(`${at}/say`), { text: '', thread: null, quote: null, everywhere: false, level: '', key: newKey(), ...linked }, files)
    if (!ok) return act.say(reason)
    const events = value?.events ?? (value?.event ? [value.event] : [])
    if (folder !== null && events.length > 0) await act.run(post(`${at}/filed`), { events, folder })
  }
  const add = async (picked: readonly Upload[]) => {
    if (!isOpen) return act.say(t(isKnown ? 'lock.closed' : 'files.inside'))
    const files = picked.filter((file) => file.size <= MOST_BYTES)
    if (files.length < picked.length) act.say(t('problem.tooLarge'))
    if (files.length === 0) return
    await send(files.map((file) => file.id), { nodes: [], copies: [] })
  }
  const move = (id: string, into: number | null) => void act.run(post(`${at}/filed`), { events: [id], folder: into })
  return { show, save, add, link: (linked: Linked) => send([], linked), move, isOpen, state }
}
