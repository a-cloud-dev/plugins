import { Access, Button, Dialog, Select, Text, Toast, useCall, useFound, useState, useT, useVisit } from '@a-cloud/ui'
import { get, put, type Desk } from '../generated.ts'
import { peopleIn, type Person } from './heard.ts'

type Given = NonNullable<Desk['sharing']>
type Props = { project: string; sharing: Given | null | undefined; isOpen: boolean; onClose: () => void }
type Role = 'view' | 'comment' | 'edit'
type Found = { query: string; people: Person[] }

const ROLES: Role[] = ['view', 'comment', 'edit']

export function Sharing({ project, sharing, isOpen, onClose }: Props) {
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const [wrong, setWrong] = useState<string | null>(null)
  const [heir, setHeir] = useState<string | null>(null)
  const { found, onSearch } = useFound(async (query: string): Promise<Found> => {
    const { data } = await call('get', get('/people'), { q: query })
    return { query, people: peopleIn(data) }
  })
  const set = async (id: string, role: string | null) => {
    const errors = await visit('put', put(`/projects/${project}/sharing`), { id, role }, { only: ['sharing'] })
    setWrong(Object.values(errors)[0] ?? null)
  }
  const writers = (sharing?.entries ?? []).filter(({ id, role }) => id.startsWith('user:') && role === 'edit')
  const chosen = writers.find(({ id }) => id === heir)
  const give = async () => {
    const errors = await visit('put', put(`/projects/${project}/owner`), { id: heir ?? '' })
    setHeir(null)
    const problem = Object.values(errors)[0]
    if (problem === undefined) onClose()
    setWrong(problem ?? null)
  }
  return (
    <>
      <Dialog title={t('share.title')} open={isOpen} onClose={onClose}>
        {sharing ? (
          <Access
            autoFocus
            first="edit"
            roles={ROLES.map((role) => ({ value: role, label: t(`role.${role}`) }))}
            owner={{ id: sharing.owner.id, title: sharing.owner.title }}
            entries={sharing.entries.map(({ id, title, group, role }) => ({ id, title, group, role: role ?? 'view' }))}
            found={found}
            onSearch={onSearch}
            onAdd={({ id, role }) => void set(id, role ?? 'edit')}
            onRole={({ id, role }) => void set(id, role)}
            onRemove={(id) => void set(id, null)}
          />
        ) : null}
        {writers[0] ? <Button variant="quiet" onPress={() => setHeir(writers[0]?.id ?? null)}>{t('give')}</Button> : null}
      </Dialog>
      <Dialog title={t('give.title')} open={isOpen && heir !== null} onClose={() => setHeir(null)} confirm={{ label: t('give.do') }} onConfirm={() => void give()}>
        <Select label={t('give.to')} value={heir ?? ''} options={writers.map(({ id, title }) => ({ value: id, label: title }))} onChange={setHeir} />
        <Text>{t('give.about').replaceAll('{name}', chosen?.title ?? '')}</Text>
      </Dialog>
      {wrong ? <Toast key={wrong} message={wrong} /> : null}
    </>
  )
}
