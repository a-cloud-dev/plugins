import { Button, MultiSelectField, Popover, Row, ToggleChip, useRemember, useState } from '@a-cloud/ui'
import { choiceOf, countOf, writtenOf, type Choice, type Options } from './board-choice.ts'
import { useText } from './model.ts'
import { isPhone } from './screen.ts'

const FACES = 6
const MOST_OPTIONS = 500
const KINDS = ['people', 'types', 'epics', 'labels'] as const

export function useChoice(project: string, address: string) {
  const [kept, setKept] = useRemember('', `only:${project}`)
  const start = address || kept
  const [held, setHeld] = useState({ address, written: start })
  const written = held.address === address ? held.written : start
  const keep = (choice: Choice) => {
    const next = writtenOf(choice)
    setHeld({ address, written: next })
    setKept(next)
    return next
  }
  return { choice: choiceOf(written), written, keep }
}

type BoardFilterProps = { options: Options; choice: Choice; me: string; onChange: (choice: Choice) => void; ready?: string[]; quick?: number[]; onQuick?: (at: number, on: boolean) => void }

export function BoardFilter({ options, choice, me, onChange, ready = [], quick = [], onQuick }: BoardFilterProps) {
  const t = useText()
  const phone = isPhone()
  const flip = (person: string, on: boolean) => onChange({ ...choice, people: on ? [...choice.people, person] : choice.people.filter((entry) => entry !== person) })
  const others = options.people.filter((person) => person.value !== me && person.value !== '')
  const short = (name: string) => {
    const first = name.split(' ')[0] ?? name
    return others.filter((person) => person.label.split(' ')[0] === first).length > 1 ? name : first
  }
  const faces = phone ? [] : others.slice(0, FACES)
  const titles = { people: t('prj.field.assignee'), types: t('prj.field.type'), epics: t('prj.field.epic'), labels: t('prj.field.labels') }
  const count = countOf(choice) + (phone ? quick.length : 0)
  const named = { ...options, people: options.people.map((person) => ({ ...person, label: person.label || t('prj.unassigned') })) }
  const mine = <ToggleChip label={t('prj.filter.mine')} pressed={choice.people.includes(me)} onChange={(on) => flip(me, on)} />
  const recent = <ToggleChip label={t('prj.filter.recent')} pressed={choice.recent} onChange={(next) => onChange({ ...choice, recent: next })} />
  const chips = ready.map((name, at) => <ToggleChip key={at} label={name} pressed={quick.includes(at)} onChange={(on) => onQuick?.(at, on)} />)
  const clear = countOf(choice) === 0 ? null : <Button variant="text" onPress={() => onChange(choiceOf(''))}>{t('prj.board.filterClear')}</Button>
  return (
    <>
      {phone ? null : mine}
      {faces.map((person) => <ToggleChip key={person.value} label={short(person.label)} pressed={choice.people.includes(person.value)} onChange={(on) => flip(person.value, on)} />)}
      <Popover label={count === 0 ? t('prj.board.narrow') : t('prj.board.narrowed', { n: count })}>
        <Row gap={2} wrap>
          {phone ? mine : null}
          {recent}
          {phone ? chips : null}
        </Row>
        {KINDS.map((kind) => (
          <MultiSelectField key={kind} label={titles[kind]} values={choice[kind].map((value) => value || '-')} options={named[kind].slice(0, MOST_OPTIONS).map(({ value, label }) => ({ value: value || '-', label }))} onChange={(values) => onChange({ ...choice, [kind]: values.map((value) => (value === '-' ? '' : value)) })} />
        ))}
        {phone ? clear : null}
      </Popover>
      {phone ? null : chips}
      {phone ? null : clear}
    </>
  )
}
