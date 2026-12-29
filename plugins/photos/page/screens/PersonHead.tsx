import { Button, Dialog, List, ListItem, Menu, Stack, Text, TextField, useCall, useState, useT, useVisit } from '@a-cloud/ui'
import type { Tell } from '../acting.ts'
import { post, type Known, type PersonRow } from '../generated.ts'

type Open = 'name' | 'join' | null
type Props = { person: PersonRow; others: readonly Known[]; tell: Tell }

export function PersonHead({ person, others, tell }: Props) {
  const t = useT()
  const visit = useVisit()
  const call = useCall()
  const [open, setOpen] = useState<Open>(null)
  const [name, setName] = useState(person.name)
  const close = () => setOpen(null)
  const known = others.filter(({ id }) => id !== person.id)
  const wanted = name.trim().toLowerCase()
  const fitting = open === 'join' ? known : known.filter((one) => wanted !== '' && one.name.toLowerCase().includes(wanted))

  const rename = async () => {
    close()
    const { errors } = await call('post', post(`/people/${person.id}/name`), { name })
    if (Object.keys(errors ?? {}).length > 0) tell(t('failed'))
  }
  const join = async (other: number) => {
    close()
    const { errors } = await call('post', post(`/people/${other}/join`), { other: Number(person.id) })
    if (Object.keys(errors ?? {}).length > 0) return tell(t('failed'))
    await visit('get', `/people/${other}`)
  }
  const items = [
    ...(known.length > 0 ? [{ id: 'join', label: t('person.join'), icon: 'people' } as const] : []),
    { id: 'hide', label: t(person.hidden ? 'person.show' : 'person.hide'), icon: 'eye' } as const,
  ]
  const choose = (id: string) => (id === 'join' ? setOpen('join') : void visit('post', post(`/people/${person.id}/hide`), { on: !person.hidden }))
  const choices = fitting.length > 0 ? (
    <List label={t('person.same')}>
      {fitting.slice(0, 20).map((one) => (
        <ListItem key={String(one.id)} title={one.name} leading={[{ kind: 'icon', icon: 'user', label: t('person') }]} onPress={() => void join(Number(one.id))} />
      ))}
    </List>
  ) : null
  return (
    <>
      <Button variant="outlined" onPress={() => setOpen('name')}>{t(person.name ? 'person.rename' : 'person.name')}</Button>
      <Menu label={t('more')} icon="more" items={items} onChoose={choose} />
      {open === 'name' ? (
        <Dialog title={t('person.name')} open confirm={{ label: t('save') }} onConfirm={() => void rename()} onClose={close}>
          <Stack gap={3}>
            <TextField label={t('album.name')} value={name} maxLength={100} autoFocus onChange={setName} />
            {choices ? <Text tone="muted" size="small">{t('person.same')}</Text> : null}
            {choices}
          </Stack>
        </Dialog>
      ) : null}
      {open === 'join' ? <Dialog title={t('person.join')} description={t('person.joining')} open onClose={close}>{choices}</Dialog> : null}
    </>
  )
}
