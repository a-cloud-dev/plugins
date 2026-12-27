import { Dialog, DropArea, FileField, FilePicker, List, ListItem, NavAction, NavItem, NavSection, Page, Section, Stack, Text, Toast, useNarrow, useState, useT, useVisit } from '@a-cloud/ui'
import { get, post, remove, type Recent, type Start as Props } from '../generated.ts'
import { PDF, useBeginning, WAYS, type Upload, type Way } from './beginning.ts'
import { Tiles } from './Tiles.tsx'

const AS_PAGES = 5

const stemOf = (name: string): string => name.replace(/\.pdf$/i, '')

type Listed = { files: readonly Recent[]; empty: string; onAct: (file: Recent, action: string) => void }

function Files({ files, empty, onAct }: Listed) {
  const t = useT()
  return (
    <List label={t('recent')} empty={empty}>
      {files.map((file) => (
        <ListItem
          key={file.file}
          title={file.name}
          to={`/edit/${file.file}`}
          leading={[{ kind: 'icon', icon: 'pdf', label: 'PDF' }]}
          trailing={[{ kind: 'date', value: file.seen, show: 'relative' }]}
          actions={[
            { id: 'pin', icon: 'bookmark', label: t(file.pinned ? 'unpin' : 'pin'), pressed: file.pinned },
            { id: 'forget', icon: 'close', label: t('forget') },
          ]}
          onAction={(action) => onAct(file, action)}
        />
      ))}
    </List>
  )
}

function Opened({ recent, pinned, words }: { recent: readonly Recent[]; pinned: boolean; words: string }) {
  const t = useT()
  const visit = useVisit()
  const act = (file: Recent, action: string) => void (action === 'pin' ? visit('post', post(`/recent/${file.file}/pin`), { pinned: !file.pinned }) : visit('delete', remove(`/recent/${file.file}`)))
  const hear = (type: string, data: unknown) => {
    const file = recent.find((held) => held.file === data)
    if (file && type === 'open') return void visit('get', get(`/edit/${file.file}`))
    if (file) act(file, type)
  }
  if (!words && recent.length === 0) return <Text tone="muted">{t(pinned ? 'pinned.empty' : 'recent.empty')}</Text>
  const shown = recent.filter(({ name }) => name.toLowerCase().includes(words))
  const pages = words ? [] : shown.slice(0, AS_PAGES)
  const rest = shown.slice(pages.length)
  return (
    <Section title={t(pinned ? 'pinned' : 'recent')}>
      <Stack gap={3}>
        {pages.length > 0 ? <Tiles label={t('recent')} look="pages" tiles={pages.map(({ file, name, pinned }) => ({ id: file, label: stemOf(name), icon: 'pdf', tone: 'red', marked: pinned, held: true }))} onMessage={hear} /> : null}
        {words || rest.length > 0 ? <Files files={rest} empty={t('search.empty')} onAct={act} /> : null}
      </Stack>
    </Section>
  )
}

function Asked({ beginning }: { beginning: ReturnType<typeof useBeginning> }) {
  const t = useT()
  const { asking, asked, told, choose, take, leave } = beginning
  const way = asking?.what === 'file' ? asking.way : null
  return (
    <>
      <FilePicker label={t(way ? `way.${way}` : 'open')} kind="file" accept={[PDF]} write={way === 'combine' ? undefined : 'needed'} open={way !== null} onClose={leave} onChoose={({ id }) => choose(String(id))} />
      <FilePicker key={asked} label={t('folder')} kind="folder" write="needed" open={asking?.what === 'folder'} onClose={leave} onChoose={({ id }) => choose(String(id))} />
      <Dialog title={t('way.device')} open={asking?.what === 'device'} onClose={leave}>
        <FileField label={t('open')} accept={PDF} onChange={take} />
      </Dialog>
      <DropArea label={t('bring.drop')} accept={PDF} onDrop={take} />
      {told ? <Toast key={told} message={told} /> : null}
    </>
  )
}

export function Start({ recent = [], words: given = '', pinned = false }: Partial<Props>) {
  const t = useT()
  const visit = useVisit()
  const isNarrow = useNarrow()
  const beginning = useBeginning()
  const [words, setWords] = useState(given)
  const seek = (typed: string) => {
    setWords(typed)
    void visit('get', get(pinned ? '/pinned' : '/'), typed ? { words: typed } : {}, { only: ['recent'], background: true })
  }
  const hear = (type: string, data: unknown) => {
    if (type === 'way') beginning.begin(data as Way)
    if (type === 'device') beginning.take([data as Upload])
    if (type === 'failed') beginning.fail()
  }
  const wanted = words.trim().toLowerCase()
  return (
    <Page title={t(pinned ? 'pinned' : 'all')} search={{ placeholder: t('search'), value: words }} onSearch={seek} onSearchChange={seek}>
      <NavAction label={t('open')} icon="plus" items={WAYS.map(({ id, icon }) => ({ id, icon, label: t(`way.${id}`) }))} onChoose={(way) => beginning.begin(way as Way)} />
      <NavSection>
        <NavItem label={t('all')} icon="folder" to="/" active={!pinned} />
        <NavItem label={t('pinned')} icon="bookmark" to="/pinned" active={pinned} />
      </NavSection>
      {wanted || pinned ? null : (
        <Section title={t('ways')} hint={isNarrow ? undefined : t('ways.drop')}>
          <Tiles label={t('ways')} look="ways" tiles={WAYS.map(({ id, icon, tone }) => ({ id, icon, tone, label: t(`way.${id}`) }))} onMessage={hear} />
        </Section>
      )}
      <Opened recent={recent} pinned={pinned} words={wanted} />
      <Asked beginning={beginning} />
    </Page>
  )
}
