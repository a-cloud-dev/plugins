import type { ComponentProps } from 'react'
import { IconButton, Menu, SelectionBar, useState, useT } from '@a-cloud/ui'
import { post, type Shelf } from '../generated.ts'
import { DueSetting } from './Due.tsx'
import { Exporting } from './Exporting.tsx'
import { FilingList } from './Filing.tsx'
import { NoteSetting } from './Notes.tsx'
import { hasPages } from './said.ts'
import { OwnSetting, Setting, WAYS, type What } from './Setting.tsx'
import type { Queue } from './useQueue.ts'
import type { Browsing } from './useShelf.ts'

const MOST_BOUND = 20

const ITEMS = ['tag', 'untag', ...WAYS.map(({ what }) => what)] as const

const settingOf = (asking: string | null): What | undefined => ITEMS.find((what) => what === asking)

export function Chosen({ shelf, browsing, queue, resting }: { shelf: Shelf; browsing: Browsing; queue: Queue; resting: ComponentProps<typeof SelectionBar>['resting'] }) {
  const t = useT()
  const { act, chosen, setChosen } = browsing
  const [asking, setAsking] = useState<string | null>(null)
  const close = () => setAsking(null)
  const ids = chosen.map(Number)
  const papers = shelf.rows.filter(({ id }) => ids.includes(id))
  const canBind = papers.length > 0 && papers.length <= MOST_BOUND && papers.length === chosen.length && papers.every(hasPages)
  const isAway = shelf.wanted.show === 'away'
  const bringBack = async (path: '/aside' | '/away') => {
    if (await act.run('post', post(path), { ids, on: false })) setChosen([])
  }
  const items = [
    ...WAYS.map(({ what, icon, label }) => ({ id: what, icon, label: t(label) })),
    ...(papers.some(({ tags }) => tags.length > 0) ? [{ id: 'untag', icon: 'tag' as const, label: t('tag.drop') }] : []),
    ...(shelf.fields.some(({ sort }) => sort !== 'link') ? [{ id: 'own', icon: 'edit' as const, label: t('set.own') }] : []),
    { id: 'due', icon: 'clock' as const, label: t('due.set'), separator: true },
    { id: 'note', icon: 'note' as const, label: t('note.add') },
    ...(shelf.filing ? [{ id: 'filing', icon: 'archive' as const, label: t('filing.proposal'), separator: true }] : []),
    ...(canBind ? [{ id: 'bind', icon: 'page' as const, label: t(papers.length > 1 ? 'bind.join' : 'bind') }] : []),
    { id: 'export', icon: 'download' as const, label: t('export'), separator: true },
    { id: 'away', icon: 'close' as const, label: t('away.take') },
  ]
  const choose = (id: string) => {
    if (id === 'bind') return browsing.bind(papers.map((one) => one.id))
    if (id === 'away') return void queue.takeAway(ids)
    setAsking(id)
  }
  const setting = settingOf(asking)
  return (
    <>
      <SelectionBar count={chosen.length} total={shelf.rows.length} onAll={() => setChosen(shelf.rows.map(({ id }) => String(id)))} onClear={() => setChosen([])} resting={resting}>
        {isAway ? (
          <IconButton icon="undo" label={t('away.back')} onPress={() => void bringBack('/away')} />
        ) : (
          <>
            <IconButton icon="check" label={t('confirm.all')} onPress={() => void queue.confirm(ids)} />
            {shelf.wanted.show === 'open' ? <IconButton icon="clock" label={t('aside')} onPress={() => void queue.setAside(ids)} /> : null}
            {shelf.wanted.show === 'aside' ? <IconButton icon="undo" label={t('aside.back')} onPress={() => void bringBack('/aside')} /> : null}
            <IconButton icon="tag" label={t('tag.add')} onPress={() => setAsking('tag')} />
            <Menu label={t('more')} items={items} onChoose={choose} />
          </>
        )}
      </SelectionBar>
      {setting ? <Setting key={setting} what={setting} shelf={shelf} browsing={browsing} onClose={close} /> : null}
      {asking === 'own' ? <OwnSetting shelf={shelf} browsing={browsing} onClose={close} /> : null}
      {asking === 'due' ? <DueSetting ids={ids} browsing={browsing} onClose={close} /> : null}
      {asking === 'note' ? <NoteSetting ids={ids} browsing={browsing} onClose={close} /> : null}
      {asking === 'export' ? <Exporting ids={ids} shelf={shelf} browsing={browsing} onClose={close} /> : null}
      {asking === 'filing' && shelf.filing ? <FilingList rows={papers} base={shelf.filing.name} onClose={close} /> : null}
    </>
  )
}
