import { useRef, useRemember, useState, type Doc } from '@a-cloud/ui'
import type { FrameData, Picture } from './types.ts'
import { useWrite } from './visits.ts'

export type TemplateData = { frame: FrameData; me: string; id: number | null; title: string; emoji: string; description: string; doc: Doc; seen: string; images: Picture[] }
type Text = Pick<TemplateData, 'title' | 'emoji' | 'description' | 'doc'>
type Kept = Text & { place: string; seen: string; files: string[] }

export function useTemplate(data: TemplateData, base: string, onAgain: () => void) {
  const visit = useWrite()
  const place = `${data.me}:${base}:${data.id ?? 'new'}`
  const [kept, remember] = useRemember<Kept | null>(null, 'template')
  const [found] = useState(() => (kept?.place === place ? kept : null))
  const start = found ?? { title: data.title, emoji: data.emoji, description: data.description, doc: data.doc }
  const [text, setText] = useState<Text>({ title: start.title, emoji: start.emoji, description: start.description, doc: start.doc })
  const latest = useRef(text)
  const files = useRef<string[]>(found?.files ?? [])
  const [seen] = useState(found?.seen ?? data.seen)
  const [busy, setBusy] = useState(false)
  const [reason, setReason] = useState('')
  const [newer, setNewer] = useState(false)
  const keep = () => remember({ ...latest.current, place, seen, files: files.current })
  const change = (changes: Partial<Text>) => {
    latest.current = { ...latest.current, ...changes }
    setText(latest.current)
    keep()
  }
  const save = async (force = false) => {
    setBusy(true)
    const path = data.id === null ? `${base}/template` : `${base}/templates/${data.id}`
    remember(null)
    const errors = await visit(data.id === null ? 'post' : 'put', path, { ...latest.current, seen, force }, { files: files.current })
    setBusy(false)
    const { newer: other, ...rest } = errors
    setNewer(other !== undefined)
    setReason(Object.values(rest)[0] ?? '')
    if (Object.keys(errors).length > 0) keep()
  }
  const drop = () => {
    remember(null)
    void visit('get', `${base}/settings?part=templates`)
  }
  const take = async () => {
    remember(null)
    const errors = await visit('get', `${base}/templates/${data.id}/edit`)
    if (Object.keys(errors).length > 0) keep()
    else onAgain()
  }
  const add = (file: string) => {
    files.current = [...files.current, file]
  }
  return { ...text, busy, reason, newer, change, save, drop, take, add }
}
