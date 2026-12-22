import { useState } from 'react'
import type { MailThreadView } from '@/types/api'
import { useConnect } from '@/features/connect/light'
import { Button } from '@/ui/Button'
import { Menu } from '@/ui/Menu'
import { askText } from '@/ui/hooks/prompt'
import { ToolbarButton } from '@/ui/kit'
import { labelAtom, labelTitle } from '../model/labels'
import { useMailT } from '../messages'
import { MessageCard, type CardActions } from './MessageCard'
import { MoreHorizontalIcon, PlusIcon, TagIcon, ArchiveIcon, ArrowLeftIcon, FlameIcon, ForwardIcon, InboxIcon, MailIcon, ReplyAllIcon, ReplyIcon, Trash2Icon } from 'lucide-react'

export type ReaderActions = CardActions & {
  archive: () => void
  remove: () => void
  junk: () => void
  back: () => void
  inbox: boolean
  permanent: boolean
  labels: string[]
  labelThread: (name: string, value: boolean) => void
}

function LabelMenu({ thread, actions }: { thread: MailThreadView; actions: ReaderActions }) {
  const t = useMailT()
  const last = thread.messages[thread.messages.length - 1]
  const on = last?.labels ?? []
  const all = [...new Set([...actions.labels, ...on])]
  const create = () => {
    const name = askText(t('mail.label.prompt'), '')
    const atom = name ? labelAtom(name) : ''
    if (atom) actions.labelThread(atom, true)
  }
  return (
    <Menu
      trigger={<ToolbarButton icon={TagIcon} label={t('mail.label.menu')} menu />}
      entries={[
        ...all.map((name) => ({ id: name, label: labelTitle(name), checked: on.includes(name), onSelect: () => actions.labelThread(name, !on.includes(name)) })),
        ...(all.length > 0 ? [{ kind: 'separator' as const, id: 'sep' }] : []),
        { id: 'new', label: t('mail.label.new'), icon: PlusIcon, onSelect: create },
      ]}
    />
  )
}

function Toolbar({ thread, actions }: { thread: MailThreadView; actions: ReaderActions }) {
  const t = useMailT()
  const connect = useConnect()
  const latest = thread.messages[thread.messages.length - 1]
  const topicActions = connect.topic(
    {
      title: thread.subject || t('mail.noSubject'),
      text: latest?.text.slice(0, 400),
      people: latest ? [{ name: latest.from.name || latest.from.address, email: latest.from.address }] : undefined,
    },
    'mail',
  )
  return (
    <div className="flex h-toolbar shrink-0 items-center gap-1 border-b border-border px-3">
      <div className="lg:hidden">
        <ToolbarButton icon={ArrowLeftIcon} label={t('mail.back')} onClick={actions.back} />
      </div>
      <ToolbarButton icon={actions.inbox ? InboxIcon : ArchiveIcon} label={actions.inbox ? t('mail.moveToInbox') : t('mail.archive')} shortcut="e" onClick={actions.archive} />
      <ToolbarButton icon={Trash2Icon} label={actions.permanent ? t('mail.deleteForever') : t('mail.delete')} shortcut="#" onClick={actions.remove} />
      <ToolbarButton icon={FlameIcon} label={t('mail.junk')} shortcut="!" onClick={actions.junk} />
      <LabelMenu thread={thread} actions={actions} />
      <h2 className="ml-2 min-w-0 flex-1 truncate text-md font-semibold">{thread.subject || t('mail.noSubject')}</h2>
      {topicActions.length > 0 ? <Menu align="end" trigger={<ToolbarButton icon={MoreHorizontalIcon} label={t('mail.more')} />} entries={topicActions} /> : null}
    </div>
  )
}

export function ReaderPane({ thread, actions }: { thread: MailThreadView; actions: ReaderActions }) {
  const t = useMailT()
  const last = thread.messages.length - 1
  const [toggled, setToggled] = useState<string[]>([])
  const key = (at: number) => `${thread.messages[at]?.message.mailboxId}:${thread.messages[at]?.message.uid}`
  const isOpen = (at: number) => (at === last) !== toggled.includes(key(at))
  const toggle = (at: number) => setToggled(toggled.includes(key(at)) ? toggled.filter((entry) => entry !== key(at)) : [...toggled, key(at)])
  const answering = thread.messages[last]
  return (
    <div className="flex h-full min-w-0 flex-1 flex-col">
      <Toolbar thread={thread} actions={actions} />
      <div className="scroll-thin min-h-0 flex-1 overflow-y-auto">
        {thread.messages.map((message, at) => (
          <MessageCard key={key(at)} message={message} open={isOpen(at)} onToggle={() => toggle(at)} actions={actions} />
        ))}
        {answering && !answering.draft ? (
          <div className="flex gap-2 px-6 py-4">
            <Button variant="outlined" icon={ReplyIcon} onClick={() => actions.reply(answering, false)}>
              {t('mail.reply')}
            </Button>
            <Button variant="outlined" icon={ReplyAllIcon} onClick={() => actions.reply(answering, true)}>
              {t('mail.replyAll')}
            </Button>
            <Button variant="outlined" icon={ForwardIcon} onClick={() => actions.forward(answering)}>
              {t('mail.forward')}
            </Button>
          </div>
        ) : null}
      </div>
    </div>
  )
}

export function NothingOpen() {
  const t = useMailT()
  return (
    <div className="hidden h-full min-w-0 flex-1 flex-col items-center justify-center gap-2 text-muted-foreground lg:flex">
      <MailIcon className="size-8 text-subtle" />
      <p className="text-base">{t('mail.nothingOpen')}</p>
    </div>
  )
}
