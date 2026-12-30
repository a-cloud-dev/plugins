import { Button, Dialog, DropArea, FileField, FilePicker, List, ListItem, NavAction, NavItem, NavSection, Page, Row, Section, Text, Toast, useState, useT, useVisit } from '@a-cloud/ui'
import { get, post, remove, type Recent, type Start as Props } from '../generated.ts'
import { TEMPLATES, useBeginning, wayOf, WAYS } from './beginning.ts'

const ENDING = '.excalidraw'
const IN_FILES = 'application/octet-stream'
const stemOf = (name: string): string => name.replace(/\.excalidraw$/i, '')

function Boards({ recent, pinned, words }: { recent: readonly Recent[]; pinned: boolean; words: string }) {
  const t = useT()
  const visit = useVisit()
  if (!words && recent.length === 0) return <Text tone="muted">{t(pinned ? 'pinned.empty' : 'recent.empty')}</Text>
  const act = (file: Recent, action: string) => void (action === 'pin' ? visit('post', post(`/recent/${file.file}/pin`), { pinned: !file.pinned }) : visit('delete', remove(`/recent/${file.file}`)))
  return (
    <List label={t(pinned ? 'pinned' : 'recent')} empty={t('search.empty')}>
      {recent.map((file) => (
        <ListItem
          key={file.file}
          title={stemOf(file.name)}
          to={`/edit/${file.file}`}
          leading={[{ kind: 'icon', icon: 'board', label: t('editor') }]}
          trailing={[{ kind: 'date', value: file.seen, show: 'relative' }]}
          actions={[
            { id: 'pin', icon: 'bookmark', label: t(file.pinned ? 'unpin' : 'pin'), pressed: file.pinned },
            { id: 'forget', icon: 'close', label: t('forget') },
          ]}
          onAction={(action) => act(file, action)}
        />
      ))}
    </List>
  )
}

function Asked({ beginning }: { beginning: ReturnType<typeof useBeginning> }) {
  const t = useT()
  const { asking, asked, told, choose, take, leave } = beginning
  return (
    <>
      <FilePicker label={t('way.files')} kind="file" accept={[IN_FILES]} open={asking?.what === 'file'} onClose={leave} onChoose={({ id }) => void choose(String(id))} />
      <FilePicker key={asked} label={t('folder')} kind="folder" write="needed" open={asking?.what === 'folder'} onClose={leave} onChoose={({ id }) => void choose(String(id))} />
      <Dialog title={t('way.device')} open={asking?.what === 'device'} onClose={leave}>
        <FileField label={t('editor')} accept={ENDING} onChange={take} />
      </Dialog>
      <DropArea label={t('bring.drop')} accept={ENDING} onDrop={take} />
      {told ? <Toast key={told} message={told} /> : null}
    </>
  )
}

export function Start({ recent = [], words: given = '', pinned = false }: Partial<Props>) {
  const t = useT()
  const visit = useVisit()
  const beginning = useBeginning()
  const [words, setWords] = useState(given)
  const seek = (typed: string) => {
    setWords(typed)
    void visit('get', get(pinned ? '/pinned' : '/'), typed ? { words: typed } : {}, { only: ['recent'], background: true })
  }
  return (
    <Page title={t(pinned ? 'pinned' : 'all')} search={{ placeholder: t('search'), value: words }} onSearch={seek} onSearchChange={seek}>
      <NavAction label={t('new')} icon="plus" items={WAYS.map(({ id, icon }) => ({ id, icon, label: t(`way.${id}`) }))} onChoose={(way) => beginning.begin(wayOf(way))} />
      <NavSection>
        <NavItem label={t('all')} icon="folder" to="/" active={!pinned} />
        <NavItem label={t('pinned')} icon="bookmark" to="/pinned" active={pinned} />
      </NavSection>
      {pinned || words !== '' ? null : (
        <Section title={t('templates')}>
          <Row gap={2} wrap>
            {TEMPLATES.map((template) => (
              <Button key={template} onPress={() => beginning.fill(template)}>
                {t(`template.${template}`)}
              </Button>
            ))}
          </Row>
        </Section>
      )}
      <Section title={t(pinned ? 'pinned' : 'recent')}>
        <Boards recent={recent} pinned={pinned} words={words.trim()} />
      </Section>
      <Asked beginning={beginning} />
    </Page>
  )
}
