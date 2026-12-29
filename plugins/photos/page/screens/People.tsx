import { AppHeader, Button, Dialog, Empty, Menu, Page, Surface, Text, Toast, useCall, useFormat, useState, useSurface, useT, useVisit, type Json } from '@a-cloud/ui'
import { useTold } from '../acting.ts'
import { post, type People as Props, type PersonRow } from '../generated.ts'
import { fieldsOf } from '../picture.ts'
import { en } from '../texts/en.ts'
import { Side } from './Side.tsx'

const WORDS = Object.keys(en).filter((key) => key.startsWith('faces.'))

const filesOf = (people: readonly PersonRow[]): Record<string, string> => Object.fromEntries(people.map(({ photo }) => [String(photo), String(photo)]))
const uploadsOf = (data: Json): string[] => (Array.isArray(data) ? data.map(String) : [])

export function People({ offered = false, on = false, ready = true, every = false, waiting = 0, people = [], alike = null, sources = [] }: Partial<Props>) {
  const t = useT()
  const { many } = useFormat()
  const visit = useVisit()
  const call = useCall()
  const canvas = useSurface()
  const { told, tell } = useTold()
  const [isAsked, setAsked] = useState(false)
  const [isPicking, setPicking] = useState(false)

  const answer = async (data: Json) => {
    const { one, other, same } = fieldsOf(data)
    const { errors } = await call('post', post('/people/same'), { one: Number(one), other: Number(other), same: same === true })
    if (Object.keys(errors ?? {}).length > 0) tell(t('failed'))
  }
  const acts: Readonly<Record<string, (data: Json) => void>> = {
    open: (data) => void visit('get', `/people/${Number(data)}`),
    same: (data) => void answer(data),
    learned: (data) => void visit('post', post('/people/knowledge'), {}, { files: uploadsOf(data) }),
    failed: () => tell(t('people.unready')),
  }
  const switchOff = () => {
    setAsked(false)
    void visit('post', post('/people/off'))
  }
  const words = Object.fromEntries(WORDS.map((key) => [key.slice('faces.'.length), t(key)]))
  const items = [
    { id: every ? 'some' : 'every', label: t(every ? 'people.some' : 'people.every'), icon: 'eye' },
    { id: 'off', label: t('people.off'), icon: 'close', danger: true },
  ] as const
  const choose = (id: string) => (id === 'off' ? setAsked(true) : void visit('get', id === 'every' ? '/people/everybody' : '/people'))
  return (
    <Page title={t('people')} fill={on}>
      <AppHeader
        title={t('people')}
        actions={
          on ? (
            <>
              {Number(waiting) > 0 ? <Text tone="muted">{many('people.waiting', Number(waiting))}</Text> : null}
              <Menu label={t('more')} icon="more" items={[...items]} onChoose={choose} />
            </>
          ) : null
        }
      />
      <Side lens="people" faces={offered} canAdd sources={sources} albums={[]} album={null} picking={isPicking} onPick={setPicking} onRemoved={() => tell(t('folder.removed'))} />
      {on ? (
        <Surface name="people" label={t('people')} height="fill" autoFocus surface={canvas} files={filesOf(people)} data={{ people: people.map((one) => ({ ...one })), alike: alike ? { one: { ...alike.one }, other: { ...alike.other } } : null, ready, waiting, words }} onMessage={({ type, data }) => acts[type]?.(data)} />
      ) : (
        <Empty icon="user" title={t('people.title')} body={t('people.text')}>
          {offered ? <Button variant="filled" onPress={() => void visit('post', post('/people/on'))}>{t('people.on')}</Button> : null}
        </Empty>
      )}
      <Dialog title={t('people.off')} description={t('people.leaving')} open={isAsked} confirm={{ label: t('people.off'), danger: true }} onConfirm={switchOff} onClose={() => setAsked(false)} />
      {told ? <Toast key={told.key} message={told.message} /> : null}
    </Page>
  )
}
