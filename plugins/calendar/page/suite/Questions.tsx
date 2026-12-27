import { Button, Dialog, Stack, type ComponentProps } from '@a-cloud/ui'
import type { Occurrence } from '@/app/engine/occurrence'
import type { Scope } from '@/app/engine/series'
import { useEnv } from '@/app/state/env'
import { isFromOutside } from '@/app/state/forward'
import type { ViewAction, ViewState } from '@/app/state/viewState'
import { alignedPatch } from '@/app/state/repeat'
import type { KeptWords } from '@/app/views/keptWords'
import type { createActions } from '@/app/views/pageActions'

type Props = { view: ViewState; dispatch: (action: ViewAction) => void; occurrences: ReadonlyMap<string, Occurrence>; actions: ReturnType<typeof createActions>; words: KeptWords; onRemoved: (occurrence: Occurrence) => void }
type AskProps = Pick<ComponentProps<'Dialog'>, 'title'> & { choices: readonly Scope[]; onChoose: (scope: Scope) => void; onClose: () => void }

const EVERY: readonly Scope[] = ['this', 'following', 'all']

function Ask({ title, choices, onChoose, onClose }: AskProps) {
  const { t } = useEnv()
  return (
    <Dialog title={title} open onClose={onClose}>
      <Stack gap={2}>
        {choices.map((scope) => <Button key={scope} stretch onPress={() => onChoose(scope)}>{t(`cal.scope.${scope}`)}</Button>)}
        <Button variant="text" stretch onPress={onClose}>{t('cal.cancel')}</Button>
      </Stack>
    </Dialog>
  )
}

export function Questions({ view, dispatch, occurrences, actions, words, onRemoved }: Props) {
  const { store, t } = useEnv()
  const { scope: edit, deleting, answering } = view
  const event = edit ? store.getState().events.get(edit.eventId) : undefined
  const removed = deleting ? occurrences.get(`${deleting.eventId}#${deleting.recurrenceId}`) : undefined
  const answered = answering ? occurrences.get(answering.occurrenceId) : undefined
  const noEdit = () => dispatch({ type: 'scope', value: null })
  const noDeleting = () => dispatch({ type: 'deleting', value: null })
  const noAnswer = () => dispatch({ type: 'answering', value: null })
  if (edit && event) {
    const change = (scope: Scope) => {
      noEdit()
      const { label, recurrenceId, patch, rules, isWritten } = edit
      const commit = () => actions.commitEdit(label, event, recurrenceId, rules ? alignedPatch(event, recurrenceId, patch, rules, scope) : patch, scope, rules)
      if (isWritten) words.sent(commit)
      else commit()
    }
    return <Ask title={t('cal.scope.title')} choices={edit.rules ? ['following', 'all'] : EVERY} onChoose={change} onClose={edit.isWritten ? () => words.reopen() : noEdit} />
  }
  if (removed) {
    const remove = (scope: Scope) => {
      noDeleting()
      actions.remove(removed, scope)
      onRemoved(removed)
    }
    return <Ask title={t('cal.scope.delete')} choices={EVERY} onChoose={remove} onClose={noDeleting} />
  }
  if (answering && answered) {
    const answer = (scope: Scope) => {
      noAnswer()
      actions.answer(answered, answering.said, scope)
    }
    return <Ask title={t('cal.scope.answer')} choices={isFromOutside(answered.source) ? ['this', 'all'] : EVERY} onChoose={answer} onClose={noAnswer} />
  }
  return null
}
