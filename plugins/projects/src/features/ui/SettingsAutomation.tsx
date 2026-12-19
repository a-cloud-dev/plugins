import { useState } from 'react'
import type { MemberCandidates, ProjectRuleView } from '@/types/api'
import { Button } from '@/ui/Button'
import { TextField } from '@/ui/Fields'
import { Select } from '@/ui/kit'
import { useLoadOnChange } from '@/ui/hooks/useLoadOnChange'
import { projectsApi } from '../data/projectsApi'
import { attempt } from '../model/act'
import { PRIORITIES } from '../model/meta'
import { useScope } from '../state/context'
import { Block, ItemRow } from './SettingsParts'

const EVENTS = ['created', 'moved'] as const
const ACTIONS = ['assign', 'priority', 'label', 'comment'] as const
const EMPTY_DRAFT = { name: '', event: 'created', status: 'any', action: 'label', argument: '' }

export function SettingsAutomation() {
  const { t, project, config, lookup } = useScope()
  const [loaded, setLoaded] = useState<{ rules: ProjectRuleView[]; members: MemberCandidates['people'] }>({ rules: [], members: [] })
  const { rules, members } = loaded
  const [draft, setDraft] = useState(EMPTY_DRAFT)
  const { name, event, status, action, argument } = draft
  useLoadOnChange(String(project.id), () => {
    void Promise.all([attempt(() => projectsApi.rules(project.id)), attempt(() => projectsApi.people(project.id, ''))]).then(([found, people]) => setLoaded({ rules: found ?? [], members: people ?? [] }))
  })
  const describe = (rule: ProjectRuleView) => {
    const when = rule.event === 'created' ? t('prj.rule.created') : `${t('prj.rule.moved')}: ${lookup.status(rule.toStatusId ?? 0)?.name ?? t('prj.rule.anyStatus')}`
    const value = rule.action === 'assign' ? (members.find((person) => String(person.id) === rule.argument)?.displayName ?? rule.argument) : rule.argument
    return t('prj.rule.summary', { event: when, action: t.by(`prj.rule.${rule.action}`), argument: value })
  }
  const add = async () => {
    const created = await attempt(() => projectsApi.addRule(project.id, { name: name.trim(), event, toStatusId: event === 'moved' && status !== 'any' ? Number(status) : undefined, action, argument: argument.trim() }))
    if (created) {
      setLoaded({ ...loaded, rules: [...rules, created] })
      setDraft({ ...EMPTY_DRAFT, event, action })
    }
  }
  const remove = async (id: number) => {
    await attempt(() => projectsApi.deleteRule(id))
    setLoaded({ ...loaded, rules: rules.filter((rule) => rule.id !== id) })
  }
  const statuses = config.statuses.map((entry) => ({ value: String(entry.id), label: entry.name, text: entry.name }))
  return (
    <Block title={t('prj.settings.rules')} hint={t('prj.settings.rulesHint')}>
      {rules.map((rule) => (
        <ItemRow key={rule.id} removeLabel={t('prj.delete')} onRemove={() => void remove(rule.id)}>
          <span className="min-w-35 font-medium">{rule.name}</span>
          <span className="truncate text-muted-foreground">{describe(rule)}</span>
        </ItemRow>
      ))}
      <form onSubmit={(event) => { event.preventDefault(); void add() }} className="flex flex-wrap items-end gap-3 pt-2">
        <div className="w-48"><TextField label={t('prj.rule.name')} value={name} onChange={(next) => setDraft({ ...draft, name: next.target.value })} /></div>
        <Select field label={t('prj.rule.event')} value={event} width={220} options={EVENTS.map((id) => ({ value: id, label: t.by(`prj.rule.${id}`), text: t.by(`prj.rule.${id}`) }))} onChange={(value) => setDraft({ ...draft, event: value })} />
        {event === 'moved' ? <Select field label={t('prj.rule.status')} value={status} width={160} options={[{ value: 'any', label: t('prj.rule.anyStatus'), text: t('prj.rule.anyStatus') }, ...statuses]} onChange={(value) => setDraft({ ...draft, status: value })} /> : null}
        <Select field label={t('prj.rule.action')} value={action} width={160} options={ACTIONS.map((id) => ({ value: id, label: t.by(`prj.rule.${id}`), text: t.by(`prj.rule.${id}`) }))} onChange={(value) => setDraft({ ...draft, action: value, argument: '' })} />
        {action === 'assign' ? <Select field label={t('prj.rule.argument')} value={argument} width={180} options={[{ value: '', label: t('prj.member.choose'), text: t('prj.member.choose') }, ...members.map((person) => ({ value: String(person.id), label: person.displayName, text: person.displayName }))]} onChange={(value) => setDraft({ ...draft, argument: value })} /> : null}
        {action === 'priority' ? <Select field label={t('prj.rule.argument')} value={argument} width={160} options={[{ value: '', label: '–', text: '' }, ...PRIORITIES.map((entry) => ({ value: String(entry.value), label: t(entry.key), text: t(entry.key) }))]} onChange={(value) => setDraft({ ...draft, argument: value })} /> : null}
        {action === 'label' || action === 'comment' ? <div className="w-56"><TextField label={t('prj.rule.argument')} value={argument} onChange={(next) => setDraft({ ...draft, argument: next.target.value })} /></div> : null}
        <Button variant="outlined" type="submit" disabled={name.trim() === '' || argument.trim() === ''}>{t('prj.add')}</Button>
      </form>
    </Block>
  )
}
