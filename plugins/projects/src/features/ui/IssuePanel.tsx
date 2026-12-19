import { useState } from 'react'
import type { IssueDetailView } from '@/types/api'
import { useConnect } from '@/features/connect/light'
import { PluginEntityBadges, PluginSlotHost } from '@/features/plugins/light'
import { RichField } from '@/features/richtext'
import { IconButton } from '@/ui/Button'
import { Menu, type MenuEntry } from '@/ui/Menu'
import { InlineInput } from '@/ui/kit'
import { Tabs, TabsList, TabsTrigger } from '@/ui/PanelTabs'
import { cn } from '@/ui/cn'
import { copyLink } from '@/ui/hooks/clipboard'
import { notify } from '@/ui/hooks/snackbar'
import { projectsApi } from '../data/projectsApi'
import { act } from '../model/act'
import { goTo, issueUrl } from '../model/nav'
import { richLabels, richSource } from '../model/rich'
import { useScope } from '../state/context'
import { IssueComments } from './IssueComments'
import { IssueExtras } from './IssueExtras'
import { IssueFields } from './IssueFields'
import { IssueWorklog } from './IssueWorklog'
import { IssueKey, TypeIcon } from './Glyphs'
import { CopyIcon, EllipsisVerticalIcon, ExternalLinkIcon, EyeIcon, Trash2Icon, XIcon } from 'lucide-react'

type Props = { detail: IssueDetailView; panel: boolean }

export function IssuePanel({ detail, panel }: Props) {
  const { t, project, lookup, canEdit, open } = useScope()
  const connect = useConnect()
  const [tab, setTab] = useState('comments')
  const issue = detail.issue
  const editable = canEdit && detail.mayEdit
  const remove: MenuEntry = { id: 'delete', label: t('prj.delete'), icon: Trash2Icon, danger: true, onSelect: () => void act(() => projectsApi.remove(issue.id)).then((done) => { if (done !== null) goTo(`/projects/${project.key}/issues`) }) }
  const suite = connect.topic({ title: `${issue.key}: ${issue.summary}`, link: issueUrl(project.key, issue.key) }, 'projects')
  const entries: MenuEntry[] = [
    { id: 'copy', label: t('prj.issue.copyLink'), icon: CopyIcon, onSelect: () => void copyLink(issueUrl(project.key, issue.key)).then(() => notify(t('prj.issue.linkCopied'))) },
    { id: 'watch', label: detail.watching ? t('prj.issue.unwatch') : t('prj.issue.watch'), icon: EyeIcon, onSelect: () => void act(() => projectsApi.watch(issue.id, !detail.watching)) },
    ...(suite.length > 0 ? [{ kind: 'separator' as const, id: 'sep-connect' }, ...suite] : []),
    ...(editable ? [{ kind: 'separator' as const, id: 'sep-delete' }, remove] : []),
  ]
  return (
    <div className={cn('grid grid-cols-1 gap-4', panel ? 'p-0' : 'mx-auto max-w-275 p-4 md:p-8')}>
      <div className={cn('flex h-toolbar items-center gap-2', panel && 'sticky top-0 z-10 border-b border-border bg-background px-4')}>
        <TypeIcon type={lookup.type(issue.typeId)} size={14} />
        <IssueKey value={issue.key} />
        {issue.parentKey ? <span className="text-xs text-subtle">/ {issue.parentKey}</span> : null}
        <span className="ml-auto flex items-center">
          <Menu trigger={<IconButton small icon={EllipsisVerticalIcon} label={t('prj.more')} />} entries={entries} align="end" />
          {panel ? <IconButton small icon={ExternalLinkIcon} label={t('prj.issue.openFull')} onClick={() => goTo(issueUrl(project.key, issue.key))} /> : null}
          {panel ? <IconButton small icon={XIcon} label={t('prj.close')} onClick={() => open(null)} /> : null}
        </span>
      </div>
      <div className={cn('grid grid-cols-1 gap-4', panel && 'px-4 pb-6')}>
        <InlineInput key={issue.summary} label={t('prj.field.summary')} variant="title" defaultValue={issue.summary} readOnly={!editable} onBlur={(event) => { const value = (event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement ? event.target.value : issue.summary).trim(); if (value && value !== issue.summary) void act(() => projectsApi.patch(issue.id, { summary: value })) }} />
        <div className={cn('grid grid-cols-1 items-start gap-6', !panel && 'md:grid-cols-3')}>
          {panel ? <IssueFields detail={detail} /> : null}
          <div className={cn('grid min-w-0 grid-cols-1 gap-4', !panel && 'md:col-span-2')}>
            <section>
              <h3 className="mb-1 text-xs font-medium text-subtle">{t('prj.description')}</h3>
              <RichField value={detail.description} version={issue.updatedAt} labels={richLabels(t, t('prj.description'))} source={richSource(t, project.id)} readOnly={!editable} onSave={async (description) => { await act(() => projectsApi.patch(issue.id, { description })) }} />
            </section>
            <IssueExtras detail={detail} />
            <PluginEntityBadges targetKind="issue" targetId={issue.key} />
            <PluginSlotHost target="projects.issue.sidebar" context={{ issueKey: issue.key, projectKey: project.key, issueId: issue.id }} />
            <IssueWorklog detail={detail} />
            <Tabs value={tab} onValueChange={setTab} className="gap-0 border-b border-border">
              <TabsList className="h-row">
                <TabsTrigger value="comments">{`${t('prj.comments')} (${detail.comments.length})`}</TabsTrigger>
                <TabsTrigger value="activity">{t('prj.activity')}</TabsTrigger>
              </TabsList>
            </Tabs>
            <IssueComments issueId={issue.id} comments={detail.comments} activity={detail.activity} mode={tab === 'activity' ? 'activity' : 'comments'} />
          </div>
          {panel ? null : <IssueFields detail={detail} />}
        </div>
      </div>
    </div>
  )
}
