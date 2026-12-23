import { Button, CommandPicker, FilePicker, List, ListItem, NavAction, Page, Row, SearchField, Section, Text, useState, useT, useVisit } from '@a-cloud/ui'
import { post, remove, type Recent, type Start as Props } from '../generated.ts'
import { Nav } from '../shared/Nav.tsx'
import { FACTS, KINDS, kindOf, TEMPLATES, type Kind } from '../shared/kinds.ts'

const when = (at: string, language: string): string => new Intl.DateTimeFormat(language, { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(at))

type Wish = { kind: Kind; template: string | null }

function Files({ recent }: { recent: readonly Recent[] }) {
  const t = useT()
  const visit = useVisit()
  const [words, setWords] = useState('')
  const wanted = words.trim().toLowerCase()
  const shown = recent.filter(({ name }) => name.toLowerCase().includes(wanted))
  const act = (file: Recent, action: string) => void (action === 'pin' ? visit('post', post(`/recent/${file.file}/pin`), { pinned: !file.pinned }) : visit('delete', remove(`/recent/${file.file}`)))
  return (
    <Section title={t('recent')}>
      {recent.length > 8 ? <SearchField label={t('search')} value={words} onChange={setWords} /> : null}
      <List empty={t(wanted ? 'search.empty' : 'recent.empty')}>
        {shown.map((file) => {
          const kind = kindOf(file.kind) ?? 'document'
          return (
            <ListItem
              key={file.file}
              title={file.name}
              to={`/edit/${file.file}`}
              leading={[{ kind: 'icon', icon: FACTS[kind].icon, label: t(kind), signal: FACTS[kind].signal }]}
              meta={when(file.seen, t('language'))}
              actions={[
                { id: 'pin', icon: 'bookmark', label: t(file.pinned ? 'unpin' : 'pin'), pressed: file.pinned },
                { id: 'forget', icon: 'close', label: t('forget') },
              ]}
              onAction={(action) => act(file, action)}
            />
          )
        })}
      </List>
    </Section>
  )
}

function Templates({ kind, onChoose, onClose }: { kind: Kind | null; onChoose: (wish: Wish) => void; onClose: () => void }) {
  const t = useT()
  const options = (kind ? [kind] : KINDS).flatMap((of) => TEMPLATES[of].map((name) => ({ id: `${of}:${name}`, label: `${t(name)} (${t(of)})` })))
  return (
    <CommandPicker
      label={t('template')}
      open
      options={options}
      onClose={onClose}
      onChoose={(id) => {
        const [of = 'document', template = null] = id.split(':')
        onChoose({ kind: kindOf(of) ?? 'document', template })
      }}
    />
  )
}

type Asking = { what: 'template' | 'file' | 'folder' } | { what: 'target'; wish: Wish } | null

export function Start({ kind = null, recent = [], folder = null }: Partial<Props>) {
  const t = useT()
  const visit = useVisit()
  const [asking, setAsking] = useState<Asking>(null)
  const at = kindOf(kind)
  const create = (wish: Wish, target: string | null = folder?.id ?? null) => {
    if (target === null) return setAsking({ what: 'target', wish })
    setAsking(null)
    void visit('post', post('/new'), { ...wish, folder: target, language: t('language') })
  }
  return (
    <Page title={at ? t(FACTS[at].plural) : t('all')}>
      <NavAction label={t(at ?? 'document')} icon="plus" onPress={() => create({ kind: at ?? 'document', template: null })} />
      <Nav at={at ?? 'all'} />
      <Section title={t('new')}>
        <Row wrap>
          {(at ? [at] : KINDS).map((of) => (
            <Button key={of} variant={at || of === 'document' ? 'filled' : 'outlined'} onPress={() => create({ kind: of, template: null })}>
              {t(of)}
            </Button>
          ))}
          <Button onPress={() => setAsking({ what: 'template' })}>{t('templates')}</Button>
          <Button onPress={() => setAsking({ what: 'file' })}>{t('open')}</Button>
        </Row>
        {folder ? (
          <Row align="start">
            <Text tone="muted" size="small">{`${t('where')} ${folder.name}`}</Text>
            <Button variant="text" onPress={() => setAsking({ what: 'folder' })}>
              {t('where.change')}
            </Button>
          </Row>
        ) : null}
      </Section>
      <Files recent={recent} />
      {asking?.what === 'template' ? <Templates kind={at} onChoose={create} onClose={() => setAsking(null)} /> : null}
      <FilePicker label={t('open')} kind="file" write open={asking?.what === 'file'} onClose={() => setAsking(null)} onChoose={({ id }) => void visit('post', post('/open'), { file: String(id) })} />
      <FilePicker label={t('folder')} kind="folder" write open={asking?.what === 'target' || asking?.what === 'folder'} onClose={() => setAsking(null)} onChoose={({ id }) => (asking?.what === 'target' ? create(asking.wish, String(id)) : void visit('post', post('/place'), { folder: String(id) }).then(() => setAsking(null)))} />
    </Page>
  )
}
