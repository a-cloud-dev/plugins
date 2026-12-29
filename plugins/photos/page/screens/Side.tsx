import { Dialog, FilePicker, NavAction, NavItem, NavSection, useState, useT, useVisit } from '@a-cloud/ui'
import { post, remove, type Lens, type Place } from '../generated.ts'

type Props = { lens: Lens; canAdd: boolean; sources: readonly Place[]; picking: boolean; onPick: (on: boolean) => void; onRemoved: () => void }

const VIEWS = [
  { lens: 'all', to: '/', icon: 'picture' },
  { lens: 'favourites', to: '/favourites', icon: 'star' },
  { lens: 'archive', to: '/archive', icon: 'archive' },
] as const

export function Side({ lens, canAdd, sources, picking, onPick, onRemoved }: Props) {
  const t = useT()
  const visit = useVisit()
  const [picked, setPicked] = useState(0)
  const add = (id: string) => {
    onPick(false)
    setPicked(picked + 1)
    void visit('post', post('/folders'), { folder: id })
  }
  const [leaving, setLeaving] = useState<Place | null>(null)
  const leave = async (id: number) => {
    setLeaving(null)
    await visit('delete', remove(`/folders/${id}`))
    onRemoved()
  }
  return (
    <>
      {canAdd ? <NavAction label={t('folder.add')} icon="plus" onPress={() => onPick(true)} /> : null}
      <NavSection>
        {VIEWS.map(({ lens: name, to, icon }) => (
          <NavItem key={name} label={t(name)} icon={icon} to={to} active={lens === name} />
        ))}
      </NavSection>
      {sources.length > 0 ? (
        <NavSection title={t('folders')}>
          {sources.map(({ id, name }) => (
            <NavItem key={String(id)} label={name} icon="folder" menu={[{ id: 'remove', label: t('folder.remove'), icon: 'close' }]} onPress={() => setLeaving({ id, name, walked: true })} onChoose={() => setLeaving({ id, name, walked: true })} />
          ))}
        </NavSection>
      ) : null}
      <Dialog
        title={leaving?.name ?? ''}
        description={t('folder.leave')}
        open={leaving !== null}
        confirm={{ label: t('folder.remove') }}
        onConfirm={() => void (leaving && leave(Number(leaving.id)))}
        onClose={() => setLeaving(null)}
      />
      <FilePicker key={picked} label={t('folder.add')} kind="folder" open={picking} onClose={() => onPick(false)} onChoose={({ id }) => add(String(id))} />
    </>
  )
}
