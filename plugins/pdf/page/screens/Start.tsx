import { FilePicker, List, ListItem, Page, Section, Button, Row, useState, useT, useVisit } from '@a-cloud/ui'
import { get, post, remove, type Recent, type Start as Props } from '../generated.ts'

const when = (at: string, language: string): string => new Intl.DateTimeFormat(language, { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(at))

function Files({ recent, wanted }: { recent: readonly Recent[]; wanted: string }) {
  const t = useT()
  const visit = useVisit()
  const shown = recent.filter(({ name }) => name.toLowerCase().includes(wanted))
  const act = (file: Recent, action: string) => void (action === 'pin' ? visit('post', post(`/recent/${file.file}/pin`), { pinned: !file.pinned }) : visit('delete', remove(`/recent/${file.file}`)))
  return (
    <Section title={t('recent')}>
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

export function Start({ recent = [], words: given = '' }: Partial<Props>) {
  const t = useT()
  const visit = useVisit()
  const [asking, setAsking] = useState(false)
  const [words, setWords] = useState(given)
  const seek = (typed: string) => {
    setWords(typed)
    void visit('get', get('/'), typed ? { words: typed } : {}, { only: ['recent'], background: true })
  }
  return (
    <Page title={t('all')} nav="none" search={{ placeholder: t('search'), value: words, commands: [{ id: 'open', label: t('open'), icon: 'open' }] }} onSearch={seek} onSearchChange={seek} onCommand={() => setAsking(true)}>
      <Row>
        <Button variant="filled" onPress={() => setAsking(true)}>
          {t('open')}
        </Button>
      </Row>
      <Files recent={recent} wanted={words.trim().toLowerCase()} />
      <FilePicker label={t('open')} kind="file" accept={['application/pdf']} write="needed" open={asking} onClose={() => setAsking(false)} onChoose={({ id }) => void visit('post', post('/open'), { file: String(id) })} />
    </Page>
  )
}
