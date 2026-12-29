import { Access, Dialog, Toast, useCall, useFound, useState, useT, useVisit } from '@a-cloud/ui'
import { get, put, type Desk } from '../generated.ts'

type Given = NonNullable<Desk['sharing']>
type Props = { project: string; sharing: Given | null | undefined; isOpen: boolean; onClose: () => void }
type Role = 'view' | 'comment' | 'edit'
type Found = { query: string; people: { id: string; title: string; group: boolean }[] }

const ROLES: Role[] = ['view', 'comment', 'edit']

export function Sharing({ project, sharing, isOpen, onClose }: Props) {
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const [wrong, setWrong] = useState<string | null>(null)
  const { found, onSearch } = useFound(async (query: string): Promise<Found | undefined> => {
    const { data } = await call('get', get('/people'), { q: query })
    const people = data as Given['entries'] | undefined
    return people && { query, people: people.map(({ id, title, group }) => ({ id, title, group })) }
  })
  const set = async (id: string, role: string | null) => {
    const errors = await visit('put', put(`/projects/${project}/sharing`), { id, role }, { only: ['sharing'] })
    setWrong(Object.values(errors)[0] ?? null)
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
      </Dialog>
      {wrong ? <Toast key={wrong} message={wrong} /> : null}
    </>
  )
}
