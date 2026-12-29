import { Button, Empty, FilePicker, Page, ProgressBar, Stack, Text, Toast, useFormat, useRemember, useState, useT } from '@a-cloud/ui'
import { post, type Shelf as Props } from '../generated.ts'
import { Chosen } from './Chosen.tsx'
import { Details } from './Details.tsx'
import { Filters } from './Filters.tsx'
import { Rows } from './Rows.tsx'
import { Side } from './Side.tsx'
import { useShelf } from './useShelf.ts'
import { isNarrowed, usedIn } from './wanted.ts'

function Going({ state, checking }: Pick<Props, 'state' | 'checking'>) {
  const t = useT()
  const { fill } = useFormat()
  const done = state.all - state.waiting
  const said = fill('progress', { done: String(done), all: String(state.all) })
  if (state.waiting > 0) {
    return (
      <Stack gap={1}>
        <Text tone="muted">{said}</Text>
        <ProgressBar value={done / state.all} label={said} />
      </Stack>
    )
  }
  return state.looking || checking ? <Text tone="muted">{t(state.looking ? 'looking' : 'checking')}</Text> : null
}

export function Shelf(shelf: Props) {
  const t = useT()
  const { wanted, rows, state, folders } = shelf
  const browsing = useShelf(shelf)
  const { act, open, seek } = browsing
  const [adding, setAdding] = useState(false)
  const [look, setLook] = useRemember('look', 'rows')
  const row = rows.find(({ id }) => id === open)
  const add = async (folder: string) => {
    setAdding(false)
    const added = await act.ask<string>('post', post('/folders'), { folder })
    if (!added) return
    act.say(t(added === 'known' ? 'folder.known' : 'folder.added'))
    seek(wanted.words)
  }
  const isBlank = rows.length === 0
  const isAllChecked = wanted.show === 'open' && wanted.words === '' && usedIn(wanted) === 1
  return (
    <Page title={wanted.show ? t(`show.${wanted.show}`) : t('all')} search={{ placeholder: t('search'), value: wanted.words }} onSearch={seek} onSearchChange={seek}>
      <Side shelf={shelf} browsing={browsing} onAdd={() => setAdding(true)} />
      {folders.length === 0 ? (
        <Empty icon="folder" title={t('start')} body={t('start.text')}>
          <Button variant="filled" onPress={() => setAdding(true)}>{t('folder.add')}</Button>
        </Empty>
      ) : (
        <Stack gap={3}>
          <Going state={state} checking={shelf.checking} />
          <Chosen shelf={shelf} browsing={browsing} resting={<Filters shelf={shelf} browsing={browsing} tiles={look === 'tiles'} onTiles={(on) => setLook(on ? 'tiles' : 'rows')} />} />
          {isBlank && isNarrowed(wanted) ? <Empty icon={isAllChecked ? 'check' : 'search'} title={t(isAllChecked ? 'empty.open' : 'empty')} body={t(isAllChecked ? 'empty.open.text' : 'empty.text')} /> : null}
          {isBlank && !isNarrowed(wanted) && !browsing.isBusy ? <Empty icon="folder" title={t('empty.folder')} body={t('empty.folder.text')} /> : null}
          {isBlank ? null : <Rows shelf={shelf} browsing={browsing} tiles={look === 'tiles'} />}
        </Stack>
      )}
      {row ? <Details row={row} shelf={shelf} browsing={browsing} /> : null}
      <FilePicker label={t('folder.add')} kind="folder" open={adding} onClose={() => setAdding(false)} onChoose={({ id }) => void add(String(id))} />
      {act.message ? <Toast key={act.message} message={act.message} /> : null}
    </Page>
  )
}
