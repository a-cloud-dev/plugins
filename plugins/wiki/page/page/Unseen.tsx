import { Button, Callout, Row, useEffect, useFormat, useRemember, useState, useT, type Doc } from '@a-cloud/ui'
import { useAsk } from '../shared/act.ts'
import { mentioned } from '../shared/doc.ts'
import { joined } from '../shared/format.ts'
import type { PageInfo, Party, Person, Remark } from '../shared/types.ts'

type Props = { page: PageInfo; doc: Doc | null; comments: Remark[]; asked: number; onShare: (people: Party[]) => void }

export function Unseen({ page, doc, comments, asked, onShare }: Props) {
  const t = useT()
  const { fill } = useFormat()
  const { ask } = useAsk()
  const [people, setPeople] = useState<Person[]>([])
  const [hidden, hide] = useRemember('', 'unseen')
  const isMine = [page.editor, ...page.with].some((one) => one?.id === page.me.id)
  const said = comments.filter((one) => one.mine && one.resolved_at === null)
  const named = [...(isMine ? mentioned(doc) : []), ...said.flatMap((one) => mentioned(one.body))]
  const key = [...new Set(named)].sort().join(',')
  useEffect(() => {
    let current = true
    setPeople([])
    if (key !== '') void ask<Person[]>(`/pages/${page.id}/unseen`, []).then((found) => current && setPeople(found))
    return () => {
      current = false
    }
  }, [page.id, page.restricted, key, asked])
  const shown = `${page.id}:${people.map((one) => one.id).join(',')}`
  if (people.length === 0 || hidden === shown) return null
  return (
    <Callout tone="warning" title={fill(people.length === 1 ? 'unseen.one' : 'unseen.many', { names: joined(t, people) })}>
      <Row gap={2}>
        <Button onPress={() => onShare(people.map((one) => ({ kind: 'user', id: one.id, name: one.name })))}>{t('unseen.share')}</Button>
        <Button variant="text" onPress={() => hide(shown)}>
          {t('unseen.hide')}
        </Button>
      </Row>
    </Callout>
  )
}
