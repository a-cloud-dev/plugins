import { Button, FilePicker, List, ListItem, NavAction, Page, Section, Surface, useNarrow, useState, useSurface, useT, useVisit } from '@a-cloud/ui'
import { post, remove, type Recent, type Start as Props } from '../generated.ts'
import type { en } from '../texts/en.ts'
import { FolderPicker } from '../shared/FolderPicker.tsx'
import { Nav } from '../shared/Nav.tsx'
import { useRecent } from '../shared/recent.ts'
import { FACTS, KINDS, kindOf, TEMPLATES, type Kind } from '../shared/kinds.ts'

const FEATURED = ['document:letter', 'sheet:budget', 'slides:pitch', 'document:report', 'sheet:tracker', 'slides:project', 'document:notes']
const FIRST_HEIGHT = 130

type Texts = keyof typeof en

type Wish = { kind: Kind; template: string | null; name: string | null }

type Listed = { recent: readonly Recent[]; more: boolean; words: string; onMore: () => void }

function Files({ recent, more, words, onMore }: Listed) {
  const t = useT()
  const visit = useVisit()
  const wanted = words.toLowerCase().split(' ')
  const shown = recent.filter(({ name }) => wanted.every((word) => name.toLowerCase().includes(word)))
  const act = (file: Recent, action: string) => void (action === 'pin' ? visit('post', post(`/recent/${file.file}/pin`), { pinned: !file.pinned }) : visit('delete', remove(`/recent/${file.file}`)))
  return (
    <Section title={t('recent')}>
      <List empty={t(words.trim() ? 'search.empty' : 'recent.empty')}>
        {shown.map((file) => {
          const kind = kindOf(file.kind) ?? 'document'
          return (
            <ListItem
              key={file.file}
              title={file.name}
              to={`/edit/${file.file}`}
              leading={[{ kind: 'icon', icon: FACTS[kind].icon, label: t(kind) }]}
              trailing={[{ kind: 'date', value: file.seen, show: 'relative' }]}
              actions={[
                { id: 'pin', icon: 'bookmark', label: t(file.pinned ? 'unpin' : 'pin'), pressed: file.pinned },
                { id: 'forget', icon: 'close', label: t('forget') },
              ]}
              onAction={(action) => act(file, action)}
            />
          )
        })}
      </List>
      {more ? (
        <Button variant="text" onPress={onMore}>
          {t('recent.more')}
        </Button>
      ) : null}
    </Section>
  )
}

const tilesOf = (at: Kind | null, all: boolean, t: (key: Texts) => string) => {
  const kinds = at ? [at] : KINDS
  const blank = kinds.map((kind) => ({ id: kind, label: t(at ? 'blank' : kind), kind, picture: null }))
  const made = kinds.flatMap((kind) => TEMPLATES[kind].map((name) => ({ id: `${kind}:${name}`, label: t(name), kind, picture: `${name}-${t('language')}` })))
  return [...blank, ...(at || all ? made : FEATURED.flatMap((id) => made.filter((tile) => tile.id === id)))]
}

function Gallery({ at, all, onChoose }: { at: Kind | null; all: boolean; onChoose: (wish: Wish) => void }) {
  const t = useT()
  const surface = useSurface()
  const [height, setHeight] = useState(FIRST_HEIGHT)
  const hear = ({ type, data }: { type: string; data: unknown }) => {
    if (type === 'height') setHeight(Math.min(4000, Math.max(80, Number(data))))
    if (type !== 'new') return
    const [kind = '', template = null] = String(data).split(':')
    onChoose({ kind: kindOf(kind) ?? 'document', template, name: template && t(template as Texts) })
  }
  return <Surface name="gallery" label={t('templates')} height={height} surface={surface} data={{ tiles: tilesOf(at, all, t), all, words: { back: t('templates.back'), on: t('templates.on') } }} onMessage={hear} />
}

type Asking = { what: 'file' | 'folder' } | { what: 'target'; wish: Wish } | null

export function Start({ kind = null, recent = [], more = false, folder = null }: Partial<Props>) {
  const t = useT()
  const visit = useVisit()
  const isNarrow = useNarrow()
  const [asking, setAsking] = useState<Asking>(null)
  const [all, setAll] = useState(false)
  const { words, search, shown, onMore } = useRecent({ kind, recent, more })
  const at = kindOf(kind)
  const create = (wish: Wish, target: string | null = folder?.id ?? null) => {
    if (target === null) return setAsking({ what: 'target', wish })
    setAsking(null)
    void visit('post', post('/new'), { ...wish, folder: target, language: t('language') })
  }
  const place = (target: string) => {
    if (asking?.what === 'target') return create(asking.wish, target)
    void visit('post', post('/place'), { folder: target }).then(() => setAsking(null))
  }
  const kinds = [...KINDS.map((kind) => ({ id: kind, label: t(kind), icon: FACTS[kind].icon })), { id: 'file', label: t('open'), icon: 'folder' as const, separator: true }, ...(isNarrow && folder ? [{ id: 'folder', label: t('where.change'), icon: 'folder' as const }] : [])]
  const choose = (chosen: string) => (chosen === 'file' || chosen === 'folder' ? setAsking({ what: chosen }) : create({ kind: kindOf(chosen) ?? 'document', template: null, name: null }))
  return (
    <Page title={at ? t(FACTS[at].plural) : t('all')} search={{ placeholder: t('search'), value: words }} onSearch={search} onSearchChange={search}>
      <NavAction label={t('new')} icon="plus" items={kinds} onChoose={choose} />
      <Nav at={at ?? 'all'} />
      {words.trim() ? null : (
        <Section
          title={t('new')}
          hint={folder ? `${t('where')} ${folder.name}` : undefined}
          actions={[{ id: 'all', label: t(all ? 'templates.few' : 'templates.all') }, ...(isNarrow ? [] : [...(folder ? [{ id: 'folder', label: t('where.change') }] : []), { id: 'file', label: t('open') }])]}
          onAction={(action) => (action === 'all' ? setAll(!all) : setAsking({ what: action === 'folder' ? 'folder' : 'file' }))}
        >
          <Gallery at={at} all={all} onChoose={create} />
        </Section>
      )}
      <Files {...shown} words={words} onMore={onMore} />
      <FilePicker label={t('open')} kind="file" write="needed" open={asking?.what === 'file'} onClose={() => setAsking(null)} onChoose={({ id }) => void visit('post', post('/open'), { file: String(id) })} />
      <FolderPicker open={asking?.what === 'target' || asking?.what === 'folder'} onClose={() => setAsking(null)} onChoose={place} />
    </Page>
  )
}
