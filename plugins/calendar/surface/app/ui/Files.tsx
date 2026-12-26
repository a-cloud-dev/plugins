import { useEffect, useRef } from 'react'
import { PaperclipIcon, XIcon } from 'lucide-react'
import { hear, tell } from '@/host/link'
import { Button, IconButton } from '@/ui/Button'
import { Property } from '@/ui/kit'
import type { Link } from '../engine/model'
import { useEnv } from '../state/env'
import { fileKey, filesOf } from './links'
import type { EditProps } from './EditorTimes'

export function FileButton({ link, eventId }: { link: Link; eventId: string | null }) {
  return (
    <Button compact icon={PaperclipIcon} className="max-w-full min-w-0 shrink" title={link.title} onClick={() => tell('file', { key: fileKey(link.href), event: eventId })}>
      <span className="truncate">{link.title}</span>
    </Button>
  )
}

export function FileFields({ draft, set }: EditProps) {
  const { t } = useEnv()
  const links = useRef(draft.links)
  links.current = draft.links
  const files = filesOf(draft.links)
  useEffect(() => hear<{ files: Link[] }>('attached', ({ files: added }) => set({ links: [...links.current, ...added] })), [set])
  return (
    <Property label={t('cal.files')}>
      <div className="flex w-full min-w-0 flex-col items-start gap-1">
        {files.map((link) => (
          <span key={link.href} className="flex max-w-full items-center gap-1">
            <FileButton link={link} eventId={draft.occurrenceId?.split('#')[0] ?? null} />
            <IconButton small icon={XIcon} label={t('cal.files.remove', { name: link.title })} onClick={() => set({ links: draft.links.filter(({ href }) => href !== link.href) })} />
          </span>
        ))}
        <Button compact variant="neutral" icon={PaperclipIcon} onClick={() => tell('attach')}>{t('cal.files.add')}</Button>
      </div>
    </Property>
  )
}
