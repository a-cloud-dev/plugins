import { AppHeader, Button, Hotkey, Section, Select, Text, useState, useT, useVisit } from '@a-cloud/ui'
import { More, Reach } from '../parts/Details.tsx'
import { Bar } from '../shared/Bar.tsx'
import { Frame } from '../shared/Frame.tsx'
import { useAct } from '../shared/act.ts'
import { fill } from '../shared/format.ts'
import { withQuery } from '../shared/paths.ts'
import { shownDay } from '../shared/people.ts'
import type { Fields, FrameData, Group, Member } from '../shared/types.ts'

export type MergeChosenData = { frame: FrameData; group: Group }

const SINGLE = ['name', 'nickname', 'company', 'department', 'job', 'birthday'] as const
type Single = (typeof SINGLE)[number]

const options = (members: Member[], name: Single): Member[] => members.filter((member, at) => member.fields[name] !== '' && members.findIndex((other) => other.fields[name] === member.fields[name]) === at)

export function MergeChosen({ frame, group }: MergeChosenData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const { members, result } = group
  const [choose, setChoose] = useState<Partial<Record<Single, number>>>({})
  const [keep, setKeep] = useState('')
  const differing = SINGLE.filter((name) => options(members, name).length > 1)
  const valueOf = (name: Single): string => members.find((member) => member.id === choose[name])?.fields[name] ?? result[name]
  const shown: Fields = { ...result, ...Object.fromEntries(SINGLE.map((name) => [name, valueOf(name)])) }
  const books = members.filter((member, at) => members.findIndex((other) => other.book === member.book) === at)
  const ids = members.map((member) => member.id)
  const merge = () => void act.run('post', '/merge/chosen', { ids, keep: keep === '' ? null : Number(keep), choose })
  return (
    <Frame title={t('merge.title')} frame={frame} at="merge" act={act} here={withQuery('/merge/chosen', { ids: ids.join(',') })} readable>
      <AppHeader title={fill(t('merge.count'), { n: members.length })}>
        <Bar>
          <Button onPress={() => void visit('get', '/merge')}>{t('cancel')}</Button>
          <Button variant="filled" disabled={act.busy} onPress={merge}>
            {t('merge')}
          </Button>
        </Bar>
      </AppHeader>
      {differing.length + books.length > 1 ? (
        <Section title={t('merge.differ')} hint={t('merge.differ.hint')}>
          {differing.map((name) => (
            <Select
              key={name}
              label={t(`field.${name}`)}
              value={String(options(members, name).find((member) => member.fields[name] === valueOf(name))?.id ?? '')}
              options={options(members, name).map((member) => ({ value: String(member.id), label: name === 'birthday' ? shownDay(t, member.fields[name]) : member.fields[name].slice(0, 400) }))}
              onChange={(id) => setChoose({ ...choose, [name]: Number(id) })}
            />
          ))}
          {books.length > 1 ? <Select label={t('merge.book')} value={keep || String(members[0]?.id)} options={books.map((member) => ({ value: String(member.id), label: member.book }))} onChange={setKeep} /> : null}
        </Section>
      ) : null}
      <Text size="large">{shown.name || t('nameless')}</Text>
      <Reach fields={shown} />
      <More fields={shown} />
      <Text tone="muted">{t('merge.keep')}</Text>
      <Hotkey keys="mod+enter" label={t('merge')} onPress={merge} />
      <Hotkey keys="escape" label={t('cancel')} onPress={() => void visit('get', '/merge')} />
    </Frame>
  )
}
