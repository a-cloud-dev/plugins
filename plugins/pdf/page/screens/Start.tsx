import { DropArea, FileField, FilePicker, List, ListItem, Page, Section, Button, Row, Toast, useCall, useState, useT, useVisit } from '@a-cloud/ui'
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

type Upload = { id: string; name: string }

const PDF = 'application/pdf'

function Bringing() {
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const [held, setHeld] = useState<Upload | null>(null)
  const [asked, setAsked] = useState(0)
  const [told, setTold] = useState<string | null>(null)
  const bring = async (upload: Upload, folder: string | null) => {
    const { data } = await call('post', post('/bring'), { folder }, { files: [upload.id] })
    if (typeof data === 'string') return void visit('get', get(`/edit/${data}`))
    if (folder !== null) setTold(t('folder.refused'))
    setAsked((before) => before + 1)
    setHeld(upload)
  }
  const take = (uploads: readonly Upload[]) => {
    const [first] = uploads
    setTold(null)
    if (!first) return
    if (!first.name.toLowerCase().endsWith('.pdf')) return setTold(t('bring.wrong'))
    void bring(first, null)
  }
  return (
    <>
      <FileField label={t('bring')} accept={PDF} onChange={take} />
      <DropArea label={t('bring.drop')} accept={PDF} onDrop={take} />
      <FilePicker
        key={asked}
        label={t('folder')}
        kind="folder"
        write="needed"
        open={held !== null}
        onClose={() => setHeld(null)}
        onChoose={({ id }) => {
          setHeld(null)
          if (held) void bring(held, String(id))
        }}
      />
      {told ? <Toast key={told} message={told} /> : null}
    </>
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
      <Bringing />
      <Files recent={recent} wanted={words.trim().toLowerCase()} />
      <FilePicker label={t('open')} kind="file" accept={[PDF]} write="needed" open={asking} onClose={() => setAsking(false)} onChoose={({ id }) => void visit('post', post('/open'), { file: String(id) })} />
    </Page>
  )
}
