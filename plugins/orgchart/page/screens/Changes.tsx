import { Button, List, ListItem, Row, Section, useFormat, useState, useT, useVisit } from '@a-cloud/ui'
import { useDifferences } from '../parts/Differences.tsx'
import { DeedsTold, useDeeds, type Deeds } from '../shared/deeds.tsx'
import { Frame } from '../shared/Frame.tsx'
import { boardPath, type Ahead, type Changes as ChangesData, type Step } from '../shared/types.ts'

function useWords() {
  const t = useT()
  const { fill, many } = useFormat()
  return (step: Step) => {
    const [line] = step.lines
    const isOne = step.count === 1 && line !== undefined
    return fill(`did.${step.action}`, { by: step.by, what: isOne ? line.label : many('positions', step.count) })
  }
}

function useSaid() {
  const t = useT()
  const { many } = useFormat()
  const differences = useDifferences()
  return (step: Step) => {
    const lines = step.lines.map((line) => {
      const what = line.kind === 'removed' && step.action !== 'removed' ? t('line.removed') : differences(line.differences)
      if (step.count === 1) return what
      return what === '' ? line.label : `${line.label}: ${what}`
    })
    const more = step.count > step.lines.length ? [many('changes.more', step.count - step.lines.length)] : []
    const isPlain = step.lines.every((line) => line.differences.length === 0)
    return [...lines, ...more].join(isPlain ? ', ' : '; ')
  }
}

function Waiting({ ahead, chart, deeds, onOpen }: { ahead: Ahead[]; chart: number; deeds: Deeds; onOpen: (seat: number) => void }) {
  const t = useT()
  const { fill, when } = useFormat()
  const differences = useDifferences()
  if (ahead.length === 0) return null
  const cancel = (id: number) => void deeds.act.run('delete', `/c/${chart}/planned/${id}`, undefined, { done: 'waiting.cancelled' })
  return (
    <Section title={t('ahead')} hint={t('ahead.hint')}>
      <List label={t('ahead')}>
        {ahead.map((one) => (
          <ListItem
            key={one.id}
            title={fill('ahead.line', { day: when(one.day, 'date'), name: one.label })}
            description={[one.problem === '' ? '' : fill('ahead.problem', { why: one.problem }), differences(one.differences)].filter(Boolean).join(' ')}
            wrap
            meta={one.by}
            actions={one.may_cancel ? [{ id: 'cancel', icon: 'close', label: t('waiting.cancel') }] : []}
            onPress={one.seat === null ? undefined : () => onOpen(one.seat ?? 0)}
            onAction={() => cancel(one.id)}
          />
        ))}
      </List>
    </Section>
  )
}

export function Changes({ frame, steps, ahead }: ChangesData) {
  const t = useT()
  const { when } = useFormat()
  const visit = useVisit()
  const words = useWords()
  const said = useSaid()
  const here = `/c/${frame.id}/changes`
  const deeds = useDeeds(frame.id, here)
  const [earlier, setEarlier] = useState<Step[]>([])
  const [next, setNext] = useState<number | null>()
  const from = next === undefined ? steps.next : next
  const all = [...steps.steps, ...earlier.filter((one) => !steps.steps.some((other) => other.step === one.step))]
  const open = (seat: number) => void visit('get', boardPath(frame.id, 'chart', seat))
  const more = async () => {
    const found = await deeds.act.ask<ChangesData['steps']>('get', `${here}/earlier?before=${from}`)
    if (!found) return
    setEarlier([...earlier, ...found.steps])
    setNext(found.next)
  }
  const back = async (step: Step) => {
    await deeds.act.run('post', `/c/${frame.id}/undo`, { step: step.step }, { done: 'undo.done' })
  }
  return (
    <Frame frame={frame} at="changes" readable>
      <Waiting ahead={ahead} chart={frame.id} deeds={deeds} onOpen={open} />
      <Section title={t('nav.changes')}>
        <List label={t('nav.changes')} empty={t('changes.nothing')}>
          {all.map((step) => (
            <ListItem
              key={step.step}
              title={words(step)}
              description={said(step)}
              wrap
              struck={step.undone}
              meta={when(step.at)}
              trailing={step.undone ? [{ kind: 'tag', label: t('undone') }] : []}
              actions={step.undone || step.action === 'undone' || frame.part === 'nothing' ? [] : [{ id: 'undo', icon: 'undo', label: t('undo') }]}
              onPress={step.lines[0] && step.lines[0].kind !== 'removed' ? () => open(step.lines[0]?.seat ?? 0) : undefined}
              onAction={() => void back(step)}
            />
          ))}
        </List>
        {from === null ? null : (
          <Row>
            <Button onPress={() => void more()}>{t('changes.earlier')}</Button>
          </Row>
        )}
      </Section>
      <DeedsTold deeds={deeds} />
    </Frame>
  )
}
