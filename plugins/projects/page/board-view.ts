import { useLocale, useMemo } from '@a-cloud/ui'
import { quickly, type Choice } from './board-choice.ts'
import { boardLanes, type Group } from './board-lanes.ts'
import { boardCards, boardColumns, viewOf } from './board-model.ts'
import { useText } from './model.ts'
import { fullBoard } from './lean.ts'
import { useSame } from './same.ts'
import type { BoardData, Config, LeanBoard } from './types.ts'

type Wanted = { sprint?: number; text: string; choice: Choice; grouping: Group; canEdit: boolean }

export function useBoard(lean: LeanBoard): BoardData {
  const same = useSame(lean)
  return useMemo(() => fullBoard(same), [same])
}

export function useBoardView(board: BoardData, given: Config, { sprint, text, choice, grouping, canEdit }: Wanted) {
  const t = useText()
  const locale = useLocale()
  const config = useSame(given)
  const chosen = useSame(choice)
  return useMemo(() => {
    const types = [...config.types, ...board.types]
    const held = sprint === undefined ? board.issues : board.issues.filter((issue) => issue.sprintId === sprint)
    const view = viewOf(board, config, { issues: quickly(held, types, text, chosen), grouping, t, canEdit })
    return { view, columns: boardColumns(view), cards: boardCards(view), lanes: boardLanes(view) }
  }, [board, config, sprint, text, chosen, grouping, canEdit, locale])
}
