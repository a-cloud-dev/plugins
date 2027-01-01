import { Button, List, ListItem, Section, useState, useT, type Signal } from '@a-cloud/ui'
import { colourOf } from '../shared/colours.ts'
import { FolderDialog } from '../parts/FolderDialog.tsx'
import { LabelDialog } from '../parts/LabelDialog.tsx'
import { remove } from '../generated.ts'
import { Confirm } from '../shared/Confirm.tsx'
import { fill, many } from '../shared/format.ts'
import { isFar } from '../shared/paths.ts'
import type { Folder, LabelRow } from '../shared/types.ts'
import type { TabProps } from './tab.ts'

type Asked = { kind: 'label' | 'folder'; label?: LabelRow; folder?: Folder; removing?: boolean } | null

export function LabelsTab({ view, teller, here }: TabProps) {
  const t = useT()
  const [asked, setAsked] = useState<Asked>(null)
  const { labels, folders, person } = view.frame
  const isConnected = isFar(person)
  const own = folders.filter((folder) => folder.kind === 'folder')
  const actions = [
    { id: 'edit', icon: 'edit' as const, label: t('edit') },
    { id: 'remove', icon: 'trash' as const, label: t('remove') },
  ]
  const close = () => setAsked(null)
  const removeLabel = async (keyword: string) => {
    const done = await teller.ask<{ rest?: boolean }>('delete', remove(`/labels/${keyword}`), {})
    if (done === null) return
    await teller.reload(here)
    if (done.rest) teller.say(t('label.rest'))
  }
  return (
    <>
      <Section title={t('nav.labels')} hint={t('label.why')}>
        <List empty={t('label.none')}>
          {labels.map((label) => (
            <ListItem key={label.keyword} title={label.name} meta={label.hidden ? t('label.hidden') : undefined} leading={[{ kind: 'tag', label: ' ', signal: colourOf(label.colour) }]} actions={actions} onAction={(id) => setAsked({ kind: 'label', label, removing: id === 'remove' })} />
          ))}
        </List>
        <Button variant="outlined" onPress={() => setAsked({ kind: 'label' })}>{t('label.new')}</Button>
      </Section>
      <Section title={t('nav.folders')} hint={t(isConnected ? 'box.folders' : 'folder.why')}>
        <List empty={t('folder.none')}>
          {own.map((folder) => (
            <ListItem key={folder.id} title={folder.name} meta={many(t, 'messages', folder.total)} leading={[{ kind: 'icon', icon: 'folder', label: t('nav.folders') }]} actions={isConnected ? [] : actions} onAction={(id) => setAsked({ kind: 'folder', folder, removing: id === 'remove' })} />
          ))}
        </List>
        {isConnected ? null : <Button variant="outlined" onPress={() => setAsked({ kind: 'folder' })}>{t('folder.new')}</Button>}
      </Section>
      {asked?.kind === 'label' && !asked.removing ? <LabelDialog label={asked.label} labels={labels} here={here} teller={teller} onClose={close} /> : null}
      {asked?.kind === 'folder' && !asked.removing ? <FolderDialog folder={asked.folder} here={here} teller={teller} onClose={close} /> : null}
      {asked?.label && asked.removing ? <Confirm title={fill(t('label.remove'), { name: asked.label.name })} why={t('label.remove.why')} onClose={close} onYes={() => void removeLabel(asked.label?.keyword ?? '')} /> : null}
      {asked?.folder && asked.removing ? <Confirm title={fill(t('folder.remove'), { name: asked.folder.name })} why={t('folder.remove.why')} onClose={close} onYes={() => void teller.run('delete', remove(`/folders/${asked.folder?.id}`), {}, here)} /> : null}
    </>
  )
}
