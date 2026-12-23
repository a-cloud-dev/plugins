import { FilePicker, List, ListItem, NavAction, Page, SearchField, Section, Button, Row, useState, useT, useVisit } from '@a-cloud/ui'
import { get, post, remove, type Recent, type Start as Props } from '../generated.ts'
import { Nav } from '../shared/Nav.tsx'

const when = (at: string, language: string): string => new Intl.DateTimeFormat(language, { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(at))

function Files({ recent }: { recent: readonly Recent[] }) {
  const t = useT()
  const visit = useVisit()
  const [words, setWords] = useState('')
  const wanted = words.trim().toLowerCase()
  const shown = recent.filter(({ name }) => name.toLowerCase().includes(wanted))
  const seek = (typed: string) => {
    setWords(typed)
    void visit('get', get('/'), { words: typed }, { only: ['recent'], background: true })
  }
  const act = (file: Recent, action: string) => void (action === 'pin' ? visit('post', post(`/recent/${file.file}/pin`), { pinned: !file.pinned }) : visit('delete', remove(`/recent/${file.file}`)))
  return (
    <Section title={t('recent')}>
      {recent.length > 8 || words ? <SearchField label={t('search')} value={words} onChange={seek} /> : null}
      <List empty={t(wanted ? 'search.empty' : 'recent.empty')}>
        {shown.map((file) => (
          <ListItem
            key={file.file}
            title={file.name}
            to={`/edit/${file.file}`}
            leading={[{ kind: 'icon', icon: 'note', label: 'PDF', signal: 'red' }]}
            meta={when(file.seen, t('language'))}
            actions={[
              { id: 'pin', icon: 'bookmark', label: t(file.pinned ? 'unpin' : 'pin'), pressed: file.pinned },
              { id: 'forget', icon: 'close', label: t('forget') },
            ]}
            onAction={(action) => act(file, action)}
          />
        ))}
      </List>
    </Section>
  )
}

export function Start({ recent = [] }: Partial<Props>) {
  const t = useT()
  const visit = useVisit()
  const [asking, setAsking] = useState(false)
  return (
    <Page title={t('all')}>
      <NavAction label={t('open')} icon="folder" onPress={() => setAsking(true)} />
      <Nav active />
      <Row>
        <Button variant="filled" onPress={() => setAsking(true)}>
          {t('open')}
        </Button>
      </Row>
      <Files recent={recent} />
      <FilePicker label={t('open')} kind="file" write open={asking} onClose={() => setAsking(false)} onChoose={({ id }) => void visit('post', post('/open'), { file: String(id) })} />
    </Page>
  )
}
