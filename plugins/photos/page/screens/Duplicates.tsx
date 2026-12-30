import { AppHeader, Button, Dialog, Empty, List, ListItem, Page, Section, Stack, Text, Toast, useCall, useFormat, useState, useT } from '@a-cloud/ui'
import { useTold } from '../acting.ts'
import { get, post, type Duplicates as Props, type Twin, type Twins } from '../generated.ts'
import { fieldsOf, idsOf, pictureOf, type Picture } from '../picture.ts'
import { useSearching } from '../searching.ts'
import { Details } from './Details.tsx'
import { Side } from './Side.tsx'

const idsIn = (pictures: readonly Twin[]): number[] => pictures.map(({ id }) => Number(id))

export function Duplicates({ groups = [], total = 0, copies = 0, waiting = 0, sources = [], albums = [], faces = false }: Partial<Props>) {
  const t = useT()
  const { many, size } = useFormat()
  const call = useCall()
  const searching = useSearching('')
  const { told, tell } = useTold()
  const [picking, setPicking] = useState(false)
  const [isAsked, setAsked] = useState(false)
  const [picture, setPicture] = useState<Picture | null>(null)

  const change = async (path: ReturnType<typeof post>, data: object) => {
    const { errors } = await call('post', path, data)
    const isDone = Object.keys(errors ?? {}).length === 0
    if (!isDone) tell(t('failed'))
    return isDone
  }
  const away = (ids: number[]) => tell(many('twins.away', ids.length), () => void change(post('/hide'), { ids, on: false }))
  const keep = async (id: number, pictures: readonly Twin[]) => {
    const ids = idsIn(pictures).filter((other) => other !== id)
    if (await change(post('/hide'), { ids, on: true })) away(ids)
  }
  const keepAll = async (ids: number[]) => {
    if (await change(post('/duplicates/part'), { ids, on: true })) tell(t('twins.kept'), () => void change(post('/duplicates/part'), { ids, on: false }))
  }
  const tidy = async () => {
    setAsked(false)
    const { data, errors } = await call('post', post('/duplicates/tidy'), {})
    if (Object.keys(errors ?? {}).length > 0) return tell(t('failed'))
    away(idsOf(fieldsOf(data).ids))
  }
  const show = async (id: number) => setPicture(pictureOf((await call('get', get(`/photos/${id}`))).data))

  const choose = (action: string, pictures: readonly Twin[]) => {
    const [best] = pictures
    if (action === 'all') void keepAll(idsIn(pictures))
    else if (best) void keep(Number(best.id), pictures)
  }
  const tile = (twin: Twin, at: number, { pictures }: Twins) => (
    <ListItem
      key={String(twin.id)}
      title={twin.name}
      lines={2}
      description={[at === 0 ? t('twins.best') : '', twin.width > 0 ? `${twin.width} × ${twin.height}` : '', size(Number(twin.size))].filter(Boolean).join(' · ')}
      leading={[{ kind: 'preview', file: twin.file, version: twin.version }]}
      trailing={[{ kind: 'place', file: twin.file }]}
      actions={[{ id: 'only', icon: 'check', label: t('twins.only') }]}
      onAction={() => void keep(Number(twin.id), pictures)}
      onPress={() => void show(Number(twin.id))}
    />
  )
  const isEmpty = groups.length === 0
  const state = Number(waiting) > 0 ? many('twins.waiting', Number(waiting)) : ''
  return (
    <Page title={t('duplicates')} {...searching}>
      <AppHeader title={t('duplicates')} actions={Number(copies) > 0 ? <Button onPress={() => setAsked(true)}>{many('twins.tidy', Number(copies))}</Button> : null} />
      <Side lens="duplicates" faces={faces} canAdd sources={sources} albums={albums} picking={picking} onPick={setPicking} tell={tell} />
      {isEmpty ? (
        <Empty icon="copy" title={t('twins.none')} body={state || t('twins.none.text')} />
      ) : (
        <Stack gap={4}>
          <Text tone="muted">{[t('twins.text'), state, Number(total) > groups.length ? many('twins.more', Number(total)).replace('{shown}', String(groups.length)) : ''].filter(Boolean).join(' ')}</Text>
          {groups.map((group) => (
            <Section
              key={String(group.pictures[0]?.id)}
              title={`${many('twins.pictures', group.pictures.length)} · ${t(group.exact ? 'twins.exact' : 'twins.near')}`}
              actions={[{ id: 'best', label: t('twins.keep') }, { id: 'all', label: t('twins.all') }]}
              onAction={(action) => choose(action, group.pictures)}
            >
              <List label={t('duplicates')} tiles>
                {group.pictures.map((twin, at) => tile(twin, at, group))}
              </List>
            </Section>
          ))}
        </Stack>
      )}
      <Dialog title={many('twins.tidy', Number(copies))} description={t('twins.ask')} open={isAsked} confirm={{ label: t('twins.do') }} onConfirm={() => void tidy()} onClose={() => setAsked(false)} />
      {picture && groups.some(({ pictures }) => idsIn(pictures).includes(Number(picture.id))) ? <Details picture={picture} onClose={() => setPicture(null)} /> : null}
      {told ? <Toast key={told.key} message={told.message} {...(told.undo ? { action: t('undo'), onAction: told.undo } : {})} /> : null}
    </Page>
  )
}
