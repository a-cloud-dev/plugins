import { Dialog, DropArea, FileField, FilePicker, List, ListItem, NavAction, NavItem, NavSection, Page, Section, Text, Toast, useState, useT, useVisit } from '@a-cloud/ui'
import { get, post, put, remove, type Listed, type Projects as Props } from '../generated.ts'
import type { en } from '../texts/en.ts'

type Row = Listed
type Place = 'all' | 'starred' | 'trash'
type Texts = keyof typeof en
type Told = { text: string; undo?: Row }

const TEMPLATES = [
  { id: 'blank', icon: 'page' },
  { id: 'article', icon: 'text-box' },
  { id: 'slides', icon: 'slide' },
  { id: 'thesis', icon: 'file' },
  { id: 'letter', icon: 'send' },
  { id: 'sheet', icon: 'note' },
] as const

type Template = (typeof TEMPLATES)[number]['id']

const EMPTY: Record<Place, Texts> = { all: 'projects.empty', starred: 'starred.empty', trash: 'trash.empty' }

const isIn = (place: Place, row: Row): boolean => (place === 'trash' ? row.trashed : !row.trashed && (place === 'all' || row.starred))

function actionsOf(row: Row, t: (key: Texts) => string) {
  if (row.trashed) {
    return [
      { id: 'back', icon: 'undo' as const, label: t('back') },
      { id: 'remove', icon: 'trash' as const, label: t('remove'), danger: true },
    ]
  }
  const own = row.is_mine ? [{ id: 'bin', icon: 'trash' as const, label: t('bin') }] : []
  return [{ id: 'star', icon: 'star' as const, label: t(row.starred ? 'unstar' : 'star'), pressed: row.starred }, { id: 'copy', icon: 'copy' as const, label: t('copy') }, ...own]
}

function useActs(tell: (told: Told) => void, ask: (row: Row) => void) {
  const t = useT()
  const visit = useVisit()
  const done = async (errors: Promise<Record<string, string>>, after?: Told) => {
    const wrong = Object.values(await errors)[0]
    if (wrong !== undefined) tell({ text: wrong.startsWith('failed') ? t('refused') : wrong })
    else if (after) tell(after)
  }
  const bin = (row: Row, on: boolean) => done(visit('put', put(`/projects/${row.id}/trashed`), { on }), on ? { text: t('bin.done').replace('{name}', row.title), undo: row } : undefined)
  return {
    bin,
    begin: (template: Template) => void done(visit('post', post('/projects'), { title: t(`template.${template}`), template })),
    bring: (upload: string) => void done(visit('post', post('/projects/zip'), {}, { files: [upload] })),
    take: (file: number) => void done(visit('post', post('/projects/from-files'), { file: String(file) })),
    erase: (row: Row) => void done(visit('delete', remove(`/projects/${row.id}`))),
    act: (row: Row, action: string) => {
      if (action === 'star') void done(visit('put', put(`/projects/${row.id}/starred`), { on: !row.starred }))
      if (action === 'copy') void done(visit('post', post(`/projects/${row.id}/copy`), { title: t('copy.name').replace('{name}', row.title) }))
      if (action === 'bin' || action === 'back') void bin(row, action === 'bin')
      if (action === 'remove') ask(row)
    },
  }
}

export function Projects({ query = '', projects = [] }: Partial<Props>) {
  const t = useT()
  const visit = useVisit()
  const [place, setPlace] = useState<Place>('all')
  const [words, setWords] = useState(query)
  const [isBringing, setBringing] = useState(false)
  const [isTaking, setTaking] = useState(false)
  const [erasing, setErasing] = useState<Row | null>(null)
  const [told, setTold] = useState<Told | null>(null)
  const { act, begin, bin, bring, erase, take } = useActs(setTold, setErasing)
  const seek = (q: string) => {
    setWords(q)
    void visit('get', get('/'), q ? { q } : {}, { only: ['projects'], background: true })
  }
  const choose = (id: string) => {
    const template = TEMPLATES.find((one) => one.id === id)
    if (template) begin(template.id)
    else if (id === 'files') setTaking(true)
    else setBringing(true)
  }
  const taken = (files: readonly { id: string }[]) => {
    setBringing(false)
    if (files[0]) bring(files[0].id)
  }
  const templates = TEMPLATES.map(({ id, icon }) => ({ id, icon, label: t(`template.${id}`) }))
  const shown = projects.filter((row) => isIn(place, row))
  const title = t(place)
  return (
    <Page title={title} search={{ placeholder: t('search'), value: words }} onSearch={seek} onSearchChange={seek}>
      <NavAction label={t('new')} icon="plus" items={[...templates, { id: 'zip', icon: 'archive', label: t('zip'), separator: true }, { id: 'files', icon: 'folder', label: t('files.take') }]} onChoose={choose} />
      <NavSection>
        <NavItem label={t('all')} icon="folder" active={place === 'all'} onPress={() => setPlace('all')} />
        <NavItem label={t('starred')} icon="star" active={place === 'starred'} onPress={() => setPlace('starred')} />
        <NavItem label={t('trash')} icon="trash" active={place === 'trash'} onPress={() => setPlace('trash')} />
      </NavSection>
      {place === 'all' && !words ? (
        <Section title={t('begin')} hint={t('begin.hint')} actions={[{ id: 'zip', label: t('zip') }, { id: 'files', label: t('files.take') }]} onAction={choose}>
          <List label={t('begin')} tiles="row">
            {templates.map(({ id, icon, label }) => (
              <ListItem key={id} title={label} leading={[{ kind: 'icon', icon, label }]} onPress={() => begin(id)} />
            ))}
          </List>
        </Section>
      ) : null}
      <Section title={place === 'all' ? t('projects') : title}>
        <List label={title} empty={t(words ? 'search.empty' : EMPTY[place])}>
          {shown.map((row) => (
            <ListItem
              key={String(row.id)}
              title={row.title}
              description={row.is_mine ? undefined : row.owner}
              to={row.trashed ? undefined : `/projects/${row.id}`}
              leading={[{ kind: 'icon', icon: 'note', label: 'LaTeX' }]}
              trailing={[{ kind: 'date', value: row.changed_at, show: 'relative' }]}
              actions={actionsOf(row, t)}
              onAction={(action) => act(row, action)}
            />
          ))}
        </List>
      </Section>
      <FilePicker label={t('files.pick')} kind="file" open={isTaking} onClose={() => setTaking(false)} onChoose={({ id: file }) => (setTaking(false), take(file))} />
      <DropArea label={t('zip.drop')} accept=".zip,application/zip" onDrop={taken} />
      <Dialog title={t('zip')} open={isBringing} onClose={() => setBringing(false)}>
        <Text>{t('zip.about')}</Text>
        <FileField label={t('zip.field')} accept=".zip,application/zip" onChange={taken} />
      </Dialog>
      <Dialog title={t('remove.sure').replace('{name}', erasing?.title ?? '')} open={erasing !== null} onClose={() => setErasing(null)} confirm={{ label: t('remove'), danger: true }} onConfirm={() => (erasing && erase(erasing), setErasing(null))}>
        <Text>{t('remove.about')}</Text>
      </Dialog>
      {told ? <Toast key={told.text} message={told.text} action={told.undo ? t('undo') : undefined} onAction={() => told.undo && void bin(told.undo, false)} /> : null}
    </Page>
  )
}
