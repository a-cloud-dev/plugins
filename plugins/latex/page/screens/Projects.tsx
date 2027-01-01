import { Dialog, DropArea, FileField, FilePicker, List, ListItem, MultiSelectField, NavAction, NavItem, NavSection, Page, Section, Text, Toast, useState, useT, useVisit } from '@a-cloud/ui'
import { get, post, put, remove, type Listed, type Projects as Props } from '../generated.ts'
import { FarForm } from './Far.tsx'
import type { Far } from './coding.ts'
import type { en } from '../texts/en.ts'

type Row = Listed
type Place = 'all' | 'starred' | 'archive' | 'trash'
type Texts = keyof typeof en
type Told = { text: string; undo?: () => void }

const TEMPLATES = [
  { id: 'blank', icon: 'page' },
  { id: 'article', icon: 'text-box' },
  { id: 'slides', icon: 'slide' },
  { id: 'thesis', icon: 'file' },
  { id: 'letter', icon: 'send' },
  { id: 'sheet', icon: 'note' },
] as const

type Template = (typeof TEMPLATES)[number]['id']

const ZIP = '.zip,application/zip'
const DOCUMENT = '.docx,.md,.markdown'
const EMPTY: Record<Place, Texts> = { all: 'projects.empty', starred: 'starred.empty', archive: 'archive.empty', trash: 'trash.empty' }

const isIn = (place: Place, tag: string, isSought: boolean, row: Row): boolean => {
  if (place === 'trash' || row.trashed) return place === 'trash' && row.trashed
  if (tag !== '') return row.tags.includes(tag)
  return place === 'starred' ? row.starred : row.archived === (place === 'archive') || (isSought && place === 'all')
}

function actionsOf(row: Row, t: (key: Texts) => string) {
  if (row.trashed) {
    return [
      { id: 'back', icon: 'undo' as const, label: t('back') },
      { id: 'remove', icon: 'trash' as const, label: t('remove'), danger: true },
    ]
  }
  const own = row.is_mine ? [{ id: 'bin', icon: 'trash' as const, label: t('bin') }] : []
  return [{ id: 'star', icon: 'star' as const, label: t(row.starred ? 'unstar' : 'star'), pressed: row.starred }, { id: 'tags', icon: 'tag' as const, label: t('tags.edit') }, { id: 'copy', icon: 'copy' as const, label: t('copy') }, { id: 'archive', icon: 'archive' as const, label: t(row.archived ? 'unarchive' : 'archive.put') }, ...own]
}

function useActs(tell: (told: Told) => void, ask: (row: Row) => void, label: (row: Row) => void) {
  const t = useT()
  const visit = useVisit()
  const done = async (errors: Promise<Record<string, string>>, after?: Told) => {
    const wrong = Object.values(await errors)[0]
    if (wrong !== undefined) tell({ text: wrong.startsWith('failed') ? t('refused') : wrong })
    else if (after) tell(after)
  }
  const bin = (row: Row, on: boolean): Promise<void> => done(visit('put', put(`/projects/${row.id}/trashed`), { on }), on ? { text: t('bin.done').replace('{name}', row.title), undo: () => void bin(row, false) } : undefined)
  const archive = (row: Row, on: boolean): Promise<void> => done(visit('put', put(`/projects/${row.id}/archived`), { on }), on ? { text: t('archive.done').replace('{name}', row.title), undo: () => void archive(row, false) } : undefined)
  return {
    tag: (row: Row, tags: string[]) => void done(visit('put', put(`/projects/${row.id}/tags`), { tags })),
    begin: (template: Template) => void done(visit('post', post('/projects'), { title: t(`template.${template}`), template })),
    beginFrom: (id: string, title: string) => void done(visit('post', post(`/projects/${id}/copy`), { title })),
    bring: (upload: string) => void done(visit('post', post('/projects/zip'), {}, { files: [upload] })),
    take: (file: number) => void done(visit('post', post('/projects/from-files'), { file: String(file) })),
    erase: (row: Row) => void done(visit('delete', remove(`/projects/${row.id}`))),
    act: (row: Row, action: string) => {
      if (action === 'star') void done(visit('put', put(`/projects/${row.id}/starred`), { on: !row.starred }))
      if (action === 'copy') void done(visit('post', post(`/projects/${row.id}/copy`), { title: t('copy.name').replace('{name}', row.title) }))
      if (action === 'bin' || action === 'back') void bin(row, action === 'bin')
      if (action === 'archive') void archive(row, !row.archived)
      if (action === 'tags') label(row)
      if (action === 'remove') ask(row)
    },
  }
}

export function Projects({ query = '', projects = [], has_code: hasCode = false }: Partial<Props>) {
  const t = useT()
  const visit = useVisit()
  const [place, setPlace] = useState<Place>('all')
  const [tag, setTag] = useState('')
  const [labelled, setLabelled] = useState('')
  const [words, setWords] = useState(query)
  const [bringing, setBringing] = useState<'zip' | 'word' | null>(null)
  const [isTaking, setTaking] = useState(false)
  const [isReaching, setReaching] = useState(false)
  const [unreached, setUnreached] = useState<string | null>('')
  const [erasing, setErasing] = useState<Row | null>(null)
  const [told, setTold] = useState<Told | null>(null)
  const { act, begin, beginFrom, bring, erase, tag: label, take } = useActs(setTold, setErasing, ({ id }) => setLabelled(String(id)))
  const seek = (q: string) => {
    setWords(q)
    void visit('get', get('/'), q ? { q } : {}, { only: ['projects'], background: true })
  }
  const offered = projects.filter((row) => row.is_template && !row.trashed)
  const templates = [...TEMPLATES.map(({ id, icon }) => ({ id: String(id), icon, label: t(`template.${id}`) })), ...offered.map(({ id, title }) => ({ id: String(id), icon: 'bookmark' as const, label: title }))]
  const choose = (id: string) => {
    const template = TEMPLATES.find((one) => one.id === id)
    const own = offered.find((row) => String(row.id) === id)
    if (template) begin(template.id)
    else if (own) beginFrom(id, own.title)
    else if (id === 'files') setTaking(true)
    else if (id === 'code') setReaching(true)
    else setBringing(id === 'word' ? 'word' : 'zip')
  }
  const reach = async (far: Far) => {
    setUnreached(null)
    const wrong = Object.values(await visit('post', post('/projects/code'), far))[0]
    setUnreached(wrong === undefined ? '' : wrong.startsWith('failed') ? t('refused') : wrong)
  }
  const taken = (files: readonly { id: string }[]) => {
    setBringing(null)
    if (files[0]) bring(files[0].id)
  }
  const tags = [...new Set(projects.flatMap((row) => (row.trashed ? [] : row.tags)))].toSorted((one, other) => one.localeCompare(other))
  const known = tags.includes(tag) ? tag : ''
  const shown = projects.filter((row) => isIn(place, known, words !== '', row))
  const labelling = projects.find(({ id }) => String(id) === labelled)
  const title = known || t(place)
  const turn = (to: Place, name = '') => (setPlace(to), setTag(name))
  return (
    <Page title={title} search={{ placeholder: t('search'), value: words }} onSearch={seek} onSearchChange={seek}>
      <NavAction label={t('new')} icon="plus" items={[...templates, { id: 'zip', icon: 'archive', label: t('zip'), separator: true }, { id: 'word', icon: 'document', label: t('word') }, { id: 'files', icon: 'folder', label: t('files.take') }, ...(hasCode ? [{ id: 'code', icon: 'refresh' as const, label: t('code.from') }] : [])]} onChoose={choose} />
      <NavSection>
        <NavItem label={t('all')} icon="folder" active={place === 'all' && known === ''} onPress={() => turn('all')} />
        <NavItem label={t('starred')} icon="star" active={place === 'starred'} onPress={() => turn('starred')} />
        <NavItem label={t('archive')} icon="archive" active={place === 'archive'} onPress={() => turn('archive')} />
        <NavItem label={t('trash')} icon="trash" active={place === 'trash'} onPress={() => turn('trash')} />
      </NavSection>
      {tags.length > 0 ? (
        <NavSection title={t('tags')}>
          {tags.map((name) => (
            <NavItem key={name} label={name} icon="tag" active={known === name} onPress={() => turn('all', name)} />
          ))}
        </NavSection>
      ) : null}
      {place === 'all' && !words && !known ? (
        <Section title={t('begin')} hint={t('begin.hint')} actions={[{ id: 'zip', label: t('zip') }, { id: 'word', label: t('word') }, { id: 'files', label: t('files.take') }, ...(hasCode ? [{ id: 'code', label: t('code.from') }] : [])]} onAction={choose}>
          <List label={t('begin')} tiles="row">
            {templates.map(({ id, icon, label }) => (
              <ListItem key={id} title={label} leading={[{ kind: 'icon', icon, label }]} onPress={() => choose(id)} />
            ))}
          </List>
        </Section>
      ) : null}
      <Section title={place === 'all' && !known ? t('projects') : title}>
        <List label={title} empty={t(words ? 'search.empty' : EMPTY[place])}>
          {shown.map((row) => (
            <ListItem
              key={String(row.id)}
              title={row.title}
              description={row.is_mine ? undefined : row.owner}
              to={row.trashed ? undefined : `/projects/${row.id}`}
              leading={[{ kind: 'icon', icon: 'note', label: 'LaTeX' }]}
              trailing={[...row.tags.slice(0, 3).map((name) => ({ kind: 'tag' as const, label: name })), { kind: 'date', value: row.changed_at, show: 'relative' }]}
              actions={actionsOf(row, t)}
              onAction={(action) => act(row, action)}
            />
          ))}
        </List>
      </Section>
      <FilePicker label={t('files.pick')} kind="file" open={isTaking} onClose={() => setTaking(false)} onChoose={({ id: file }) => (setTaking(false), take(file))} />
      <DropArea label={t('zip.drop')} accept={`${ZIP},${DOCUMENT}`} onDrop={taken} />
      <Dialog title={t(bringing ?? 'zip')} open={bringing !== null} onClose={() => setBringing(null)}>
        <Text>{t(bringing === 'word' ? 'word.about' : 'zip.about')}</Text>
        <FileField label={t(bringing === 'word' ? 'word.field' : 'zip.field')} accept={bringing === 'word' ? DOCUMENT : ZIP} onChange={taken} />
      </Dialog>
      <Dialog title={t('code.from')} open={isReaching} onClose={() => (setReaching(false), setUnreached(''))}>
        <FarForm label={t('code.from.do')} about={t('code.from.about')} wrong={unreached ?? ''} isBusy={unreached === null} onLink={(far) => void reach(far)} />
      </Dialog>
      <Dialog title={t('remove.sure').replace('{name}', erasing?.title ?? '')} open={erasing !== null} onClose={() => setErasing(null)} confirm={{ label: t('remove'), danger: true }} onConfirm={() => (erasing && erase(erasing), setErasing(null))}>
        <Text>{t('remove.about')}</Text>
      </Dialog>
      <Dialog title={t('tags.title').replace('{name}', labelling?.title ?? '')} open={labelling !== undefined} onClose={() => setLabelled('')}>
        <Text>{t('tags.about')}</Text>
        {labelling ? <MultiSelectField label={t('tags')} values={labelling.tags} options={tags.map((name) => ({ value: name, label: name }))} onChange={(names) => label(labelling, names)} onCreate={(name) => label(labelling, [...labelling.tags, name])} /> : null}
      </Dialog>
      {told ? <Toast key={told.text} message={told.text} action={told.undo ? t('undo') : undefined} onAction={() => told.undo?.()} /> : null}
    </Page>
  )
}
