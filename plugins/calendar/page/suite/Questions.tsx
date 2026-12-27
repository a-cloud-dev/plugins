import { Button, Dialog, Stack, type ComponentProps } from '@a-cloud/ui'
import type { Occurrence } from '@/engine/occurrence'
import type { Scope } from '@/engine/series'
import { useEnv } from '@/state/env'
import { isFromOutside } from '@/state/forward'
import type { ViewAction, ViewState } from '@/state/viewState'
import type { KeptWords } from '@/views/keptWords'
import { commitEdit } from '@/views/commitEdit'
import type { PageActions } from '@/views/pageActions'

type Props = { view: ViewState; dispatch: (action: ViewAction) => void; occurrences: ReadonlyMap<string, Occurrence>; actions: PageActions; words: KeptWords; onRemoved: (occurrence: Occurrence) => void }
type AskProps = Pick<ComponentProps<'Dialog'>, 'title' | 'description'> & { choices: readonly Scope[]; onChoose: (scope: Scope) => void; onClose: () => void }

const EVERY: readonly Scope[] = ['this', 'following', 'all']

function Ask({ choices, onChoose, onClose, ...heading }: AskProps) {
  const { t } = useEnv()
  return (
    <Dialog {...heading} open onClose={onClose}>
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
      const commit = () => commitEdit(store, event, edit, scope)
      if (edit.isWritten) words.sent(commit)
      else commit()
    }
    const home = store.getState().calendars.find(({ id }) => id === edit.moveTo)
    const isOnlyMoved = home !== undefined && edit.rules === undefined && Object.keys(edit.patch).length === 0
    const moves = home ? { description: t(isOnlyMoved ? 'cal.scope.moves' : 'cal.scope.movesToo', { calendar: home.name }).slice(0, 500) } : {}
    return <Ask title={t('cal.scope.title')} {...moves} choices={isOnlyMoved ? ['all'] : edit.rules ? ['following', 'all'] : EVERY} onChoose={change} onClose={edit.isWritten ? () => words.reopen() : noEdit} />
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
