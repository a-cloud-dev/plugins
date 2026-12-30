import { Button, Row, Stack, Text, useState, type Json } from '@a-cloud/ui'
import type { Link, LinkKind } from '@/engine/model'
import { useEnv } from '@/state/env'
import { filesOf } from '@/ui/links'
import { Attach } from '../Attach.tsx'
import { FileRows } from './FileRows.tsx'
import type { EditProps } from './EditorWhen.tsx'

const KINDS: readonly LinkKind[] = ['file', 'mail', 'chat', 'other']

function linkOf(value: Json): Link[] {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) return []
  const { href, title, kind, rel, contentType } = value
  if (typeof href !== 'string' || typeof title !== 'string') return []
  return [{ href, title, kind: KINDS.find((one) => one === kind) ?? 'other', ...(typeof rel === 'string' ? { rel } : {}), ...(typeof contentType === 'string' ? { contentType } : {}) }]
}

export function EditorFiles({ draft, set, event, onFile }: EditProps & { event: string | null; onFile: (link: Link) => void }) {
  const { t } = useEnv()
  const [isAttaching, setAttaching] = useState(false)
  const files = filesOf(draft.links)
  const drop = (link: Link) => set({ links: draft.links.filter(({ href }) => href !== link.href) })
  return (
    <Stack gap={2}>
      <FileRows links={draft.links} event={event} onOpen={onFile} onRemove={drop} />
      {files.length > 0 && draft.guests.length > 0 ? <Text tone="muted" size="small">{t('cal.files.guests')}</Text> : null}
      <Row><Button onPress={() => setAttaching(true)}>{t('cal.files.add')}</Button></Row>
      <Attach open={isAttaching} onFiles={(added) => set({ links: [...draft.links, ...(Array.isArray(added) ? added.flatMap(linkOf) : [])] })} onClose={() => setAttaching(false)} />
    </Stack>
  )
}
