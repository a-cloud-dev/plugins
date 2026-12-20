import { useState } from 'react'
import { useT } from '@/i18n'
import { IconButton } from '@/ui/Button'
import { InlineInput, TagChip } from '@/ui/kit'
import { send, visit } from '../data/api'
import { PlusIcon, TagIcon } from 'lucide-react'
import { Button } from '@/ui/Button'

type Props = { pageId: number; labels: readonly string[]; editable: boolean }

export function Labels({ pageId, labels, editable }: Props) {
  const t = useT()
  const [adding, setAdding] = useState(false)
  const [text, setText] = useState('')
  const save = (next: string[]) => send('put', `/wiki/pages/${pageId}/labels`, { labels: next })
  const add = () => {
    const label = text.trim().toLowerCase().replace(/\s+/g, '-')
    setText('')
    setAdding(false)
    if (label && !labels.includes(label)) save([...labels, label])
  }
  if (!editable && labels.length === 0) return null
  return (
    <div className="flex flex-wrap items-center gap-1.5" aria-label={t('wiki.labels')} role="group">
      {labels.map((label) => (
        <TagChip key={label} label={label} onClick={() => visit(`/wiki/search?label=${encodeURIComponent(label)}`)} onDelete={editable ? () => save(labels.filter((entry) => entry !== label)) : undefined} />
      ))}
      {editable && adding ? (
        <InlineInput label={t('wiki.labels.add')} value={text} autoFocus width={140} height={24} placeholder={t('wiki.labels.placeholder')} onChange={(event) => setText(event.target.value)} onBlur={add} onKeyDown={(event) => (event.key === 'Enter' ? add() : event.key === 'Escape' ? setAdding(false) : undefined)} />
      ) : null}
      {editable && !adding && labels.length > 0 ? <IconButton small icon={PlusIcon} label={t('wiki.labels.add')} onClick={() => setAdding(true)} /> : null}
      {editable && !adding && labels.length === 0 ? (
        <Button variant="text" compact icon={TagIcon} className="text-muted-foreground" onClick={() => setAdding(true)}>
          {t('wiki.labels.add')}
        </Button>
      ) : null}
    </div>
  )
}
