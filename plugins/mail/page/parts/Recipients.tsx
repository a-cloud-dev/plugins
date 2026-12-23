import { Form, List, ListItem, Stack, TextField, useCall, useEffect, useRef, useState, useT } from '@a-cloud/ui'
import type { GetPath } from '../generated.ts'
import { completed, isAddress, lastPart, nameOf } from '../shared/people.ts'
import type { Contact } from '../shared/types.ts'

const PAUSE = 120

type Props = { label: string; value: string; autoFocus?: boolean; onChange: (value: string) => void }

export function Recipients({ label, value, autoFocus, onChange }: Props) {
  const t = useT()
  const call = useCall()
  const [found, setFound] = useState<Contact[]>([])
  const asked = useRef('')
  const [typed, setTyped] = useState(false)
  const part = lastPart(value)

  useEffect(() => {
    asked.current = part
    if (!typed || part === '') return setFound([])
    const timer = setTimeout(async () => {
      const { data } = await call('get', `/suggest?text=${encodeURIComponent(part)}` as GetPath)
      if (asked.current === part) setFound((data as unknown as Contact[] | undefined) ?? [])
    }, PAUSE)
    return () => clearTimeout(timer)
  }, [part, typed])

  const take = (one: Contact) => {
    setFound([])
    onChange(completed(value, one))
  }
  const enter = () => {
    const [first] = found
    if (first) take(first)
    else if (isAddress(part)) take({ name: '', address: part })
  }
  return (
    <Form onSubmit={enter}>
      <Stack gap={1}>
        <TextField
          label={label}
          value={value}
          autoFocus={autoFocus}
          onChange={(next) => {
            setTyped(true)
            onChange(next)
          }}
        />
        {found.length > 0 ? (
          <List label={t('suggestions')}>
            {found.map((one) => (
              <ListItem key={one.address} title={nameOf(one)} description={one.name === '' ? undefined : one.address} leading={[{ kind: 'avatar', name: nameOf(one) }]} onPress={() => take(one)} />
            ))}
          </List>
        ) : null}
      </Stack>
    </Form>
  )
}
