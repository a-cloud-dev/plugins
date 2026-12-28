import { DateField, Dialog, Form, Menu, Select, TextField, useState } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { useText } from './model.ts'
import { PeopleChoice } from './people-choice.tsx'
import type { Person, Release } from './types.ts'

const MANY = 12

export type Save = (change: object) => Promise<boolean>

type DialogProps = { release: Release | null; people: Person[]; error: string; onSave: Save; onDelete: () => void; onClose: () => void }

export function ReleaseDialog({ release, people, error, onSave, onDelete, onClose }: DialogProps) {
  const t = useText()
  const [draft, setDraft] = useState({ name: release?.name ?? '', startDate: release?.startDate ?? '', releaseDate: release?.releaseDate ?? '', description: release?.description ?? '', driverId: release?.driverId ?? '', approvers: release?.approvers.map((entry) => entry.id) ?? [] })
  const set = (changes: Partial<typeof draft>) => setDraft({ ...draft, ...changes })
  const listed = (held: { id: string; name: string | null }[]) => [...people, ...held.filter((entry) => people.every((person) => person.id !== entry.id))].map((person) => ({ value: person.id, label: person.name ?? t('prj.deletedUser'), mark: { kind: 'avatar', name: person.name ?? '' } as const }))
  const drivers = listed(release?.driverId ? [{ id: release.driverId, name: release.driver }] : [])
  const submit = async () => {
    const team = { driverId: draft.driverId || null, approvers: draft.approvers }
    const dates = { startDate: draft.startDate || null, releaseDate: draft.releaseDate || null }
    const change = release ? { action: 'updateVersion', id: release.id, name: draft.name, description: draft.description, ...dates, team } : { action: 'addVersion', name: draft.name, ...dates, description: draft.description, team }
    if (await onSave(change)) onClose()
  }
  const more = async (id: string) => {
    if (id === 'delete') return onDelete()
    if (release && (await onSave({ action: 'archiveVersion', id: release.id, archived: !release.archived }))) onClose()
  }
  return (
    <Dialog title={t(release ? 'prj.release.edit' : 'prj.release.new')} open onClose={onClose}>
      <Form error={error} onSubmit={() => void submit()}>
        <TextField label={t('prj.release.name')} required maxLength={60} value={draft.name} onChange={(name) => set({ name })} />
        <DateField label={t('prj.release.start')} value={draft.startDate} onChange={(startDate) => set({ startDate })} />
        <DateField label={t('prj.release.date')} value={draft.releaseDate} onChange={(releaseDate) => set({ releaseDate })} />
        <Select label={t('prj.release.driver')} search={drivers.length > MANY} value={draft.driverId} options={[{ value: '', label: t('prj.unassigned') }, ...drivers]} onChange={(driverId) => set({ driverId })} />
        <PeopleChoice label={t('prj.release.approvers')} people={[...people, ...(release?.approvers ?? []).map(({ id, name }) => ({ id, name: name ?? '' }))]} value={draft.approvers} onChange={(approvers) => set({ approvers })} />
        <TextField label={t('prj.release.description')} multiline maxLength={1000} value={draft.description} onChange={(description) => set({ description })} />
        <Buttons label={t('prj.save')} disabled={draft.name.trim() === ''} onClose={onClose}>
          {release ? <Menu label={t('prj.more')} icon="more" items={[{ id: 'archive', icon: 'package', label: t(release.archived ? 'prj.release.unarchive' : 'prj.release.archive') }, { id: 'delete', icon: 'trash', label: t('prj.delete'), danger: true }]} onChoose={(id) => void more(id)} /> : null}
        </Buttons>
      </Form>
    </Dialog>
  )
}

export function DropRelease({ release, onSave, onClose }: { release: Release; onSave: Save; onClose: () => void }) {
  const t = useText()
  const drop = async () => {
    await onSave({ action: 'deleteVersion', id: release.id })
    onClose()
  }
  return (
    <Dialog title={`${t('prj.delete')}: ${release.name}`} description={t('prj.release.deleteHint')} open onClose={onClose}>
      <Buttons label={t('prj.delete')} danger onYes={() => void drop()} onClose={onClose} />
    </Dialog>
  )
}
