import { FileBar, useT, type FileBarStatus } from '@a-cloud/ui'
import type { en } from '../texts/en.ts'
import { FACTS, type Kind } from './kinds.ts'

export type Told = { state: string; undo: boolean; redo: boolean; comments: boolean; unsaved: boolean }
export type Commands = { all: { id: string; label: string }[]; off: string[] }

export const UNTOLD: Told = { state: '', undo: false, redo: false, comments: false, unsaved: false }
export const NO_COMMANDS: Commands = { all: [], off: [] }

type Texts = keyof typeof en

const STATES: Readonly<Record<string, Omit<FileBarStatus, 'text'> & { text: Texts }>> = {
  saved: { text: 'state.saved', icon: 'accept' },
  changed: { text: 'state.changed', icon: 'edit' },
  saving: { text: 'state.saving', icon: 'refresh' },
  conflict: { text: 'state.conflict', icon: 'warning', signal: 'red' },
  held: { text: 'state.held', icon: 'warning', signal: 'red' },
  gone: { text: 'state.gone', icon: 'lock', signal: 'red' },
  offline: { text: 'state.offline', icon: 'offline' },
  failed: { text: 'state.failed', icon: 'offline', signal: 'red' },
  locked: { text: 'state.locked', icon: 'lock' },
}

type Props = { file: string; name: string; kind: Kind; told: Told; commands: Commands; onAction: (id: string) => void; onFind: (text: string) => void; onBack: () => void }

export function Bar({ file, name, kind, told, commands, onAction, onFind, onBack }: Props) {
  const t = useT()
  const state = STATES[told.state]
  const off = new Set(commands.off)
  return (
    <FileBar
      title={name}
      icon={FACTS[kind].icon}
      node={file}
      back={{ label: t('all') }}
      status={state && { ...state, text: t(state.text) }}
      start={[
        { id: 'undo', label: t('undo'), icon: 'undo', keys: 'mod+z', disabled: !told.undo },
        { id: 'redo', label: t('redo'), icon: 'redo', keys: 'mod+y', disabled: !told.redo },
      ]}
      end={[
        { id: 'comments', label: t('comments'), icon: 'comment', pressed: told.comments, disabled: !state },
        { id: 'share', label: t('share'), icon: 'share', cloud: 'share', main: true },
        {
          id: 'more',
          label: t('more'),
          icon: 'more',
          items: [
            { id: 'rename', label: t('rename'), icon: 'edit', cloud: 'rename' },
            { id: 'versions', label: t('versions'), icon: 'clock', cloud: 'versions' },
            { id: 'download', label: t('download'), icon: 'download', cloud: 'download' },
          ],
        },
      ]}
      search={{ placeholder: t('search.file'), commands: commands.all.map(({ id, label }) => ({ id, label, disabled: off.has(id) })) }}
      onAction={onAction}
      onSearch={onFind}
      onBack={onBack}
    />
  )
}
