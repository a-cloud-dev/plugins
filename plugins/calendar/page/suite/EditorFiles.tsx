import { Button, List, ListItem, Row, Stack, useState } from '@a-cloud/ui'
import type { Link, LinkKind } from '@/app/engine/model'
import { useEnv } from '@/app/state/env'
import { filesOf } from '@/app/ui/links'
import { Attach } from '../Attach.tsx'
import type { Json } from '../relay.ts'
import type { EditProps } from './EditorWhen.tsx'

const KINDS: readonly LinkKind[] = ['file', 'mail', 'chat', 'other']

function linkOf(value: Json): Link[] {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) return []
  const { href, title, kind, rel, contentType } = value
  if (typeof href !== 'string' || typeof title !== 'string') return []
  return [{ href, title, kind: KINDS.find((one) => one === kind) ?? 'other', ...(typeof rel === 'string' ? { rel } : {}), ...(typeof contentType === 'string' ? { contentType } : {}) }]
}

export function EditorFiles({ draft, set, onFile }: EditProps & { onFile: (link: Link) => void }) {
  const { t } = useEnv()
  const [isAttaching, setAttaching] = useState(false)
  const files = filesOf(draft.links)
  const drop = (link: Link) => set({ links: draft.links.filter(({ href }) => href !== link.href) })
  return (
    <Stack gap={2}>
      {files.length > 0 ? (
        <List label={t('cal.files')}>
          {files.map((link) => <ListItem key={link.href} title={link.title || t('cal.files')} oneLine leading={[{ kind: 'icon', icon: 'paperclip', label: t('cal.files') }]} onPress={() => onFile(link)} actions={[{ id: 'remove', icon: 'close', label: t('cal.files.remove', { name: link.title }) }]} onAction={() => drop(link)} />)}
        </List>
      ) : null}
      <Row><Button onPress={() => setAttaching(true)}>{t('cal.files.add')}</Button></Row>
      <Attach open={isAttaching} onFiles={(added) => set({ links: [...draft.links, ...(Array.isArray(added) ? added.flatMap(linkOf) : [])] })} onClose={() => setAttaching(false)} />
    </Stack>
  )
}
