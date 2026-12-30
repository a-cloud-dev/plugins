import { Access, Dialog, Text, Toast, useCall, useFound, useState, useT, useVisit } from '@a-cloud/ui'
import { get, put as change, type Desk } from '../generated.ts'
import { peopleIn, type Person } from './heard.ts'

type Given = NonNullable<Desk['sharing']>
type Props = { project: string; sharing: Given | null | undefined; isOpen: boolean; onClose: () => void }
type Role = 'view' | 'comment' | 'edit'
type Found = { query: string; people: Person[] }

const ROLES: Role[] = ['view', 'comment', 'edit']
const roleIn = (value: string | undefined): Role | 'owner' => (value === 'owner' ? 'owner' : (ROLES.find((role) => role === value) ?? 'edit'))

export function Sharing({ project, sharing, isOpen, onClose }: Props) {
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const [wrong, setWrong] = useState<string | null>(null)
  const [heir, setHeir] = useState<{ id: string; title: string } | null>(null)
  const { found, onSearch } = useFound(async (query: string): Promise<Found> => {
    const { data } = await call('get', get('/people'), { q: query })
    return { query, people: peopleIn(data) }
  })
  const put = async (id: string, role: Role | null): Promise<boolean> => {
    const [problem = null] = Object.values(await visit('put', change(`/projects/${project}/sharing`), { id, role }, { only: ['sharing'] }))
    setWrong(problem)
    return problem === null
  }
  const set = async (id: string, role: Role | 'owner') => {
    if (role !== 'owner') return void (await put(id, role))
    if (!id.startsWith('user:')) return setWrong(t('give.group'))
    const one = sharing?.entries.find((entry) => entry.id === id) ?? found?.people.find((person) => person.id === id)
    setHeir({ id, title: one?.title ?? id })
  }
  const give = async () => {
    if (!heir) return
    setHeir(null)
    if (sharing?.entries.find(({ id }) => id === heir.id)?.role !== 'edit' && !(await put(heir.id, 'edit'))) return
    const errors = await visit('put', change(`/projects/${project}/owner`), { id: heir.id })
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
            roles={[...ROLES.map((role) => ({ value: role, label: t(`role.${role}`) })), { value: 'owner', label: t('give') }]}
            owner={{ id: sharing.owner.id, title: sharing.owner.title }}
            entries={sharing.entries.map(({ id, title, group, role }) => ({ id, title, group, role: role ?? 'view' }))}
            found={found}
            onSearch={onSearch}
            onAdd={({ id, role }) => void set(id, roleIn(role))}
            onRole={({ id, role }) => void set(id, roleIn(role))}
            onRemove={(id) => void put(id, null)}
          />
        ) : null}
      </Dialog>
      <Dialog title={t('give.title')} open={isOpen && heir !== null} onClose={() => setHeir(null)} confirm={{ label: t('give.do') }} onConfirm={() => void give()}>
        <Text>{t('give.about').replaceAll('{name}', heir?.title ?? '')}</Text>
      </Dialog>
      {wrong ? <Toast key={wrong} message={wrong} /> : null}
    </>
  )
}
