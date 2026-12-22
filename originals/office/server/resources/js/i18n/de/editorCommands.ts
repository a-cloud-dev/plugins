import { deEditorCmdPdf } from './editorCmdPdf'
import { deEditorCmdDeck } from './editorCmdDeck'
import { deEditorCmdSheet } from './editorCmdSheet'
import { deEditorCmdA } from './editorCmdA'
import { deEditorCmdB } from './editorCmdB'

export const deEditorCommands = { ...deEditorCmdA, ...deEditorCmdB, ...deEditorCmdSheet, ...deEditorCmdDeck, ...deEditorCmdPdf }
