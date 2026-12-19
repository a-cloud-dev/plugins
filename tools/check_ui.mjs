import { pathToFileURL } from 'node:url'
import { readFileSync, readdirSync } from 'node:fs'
import { join } from 'node:path'
import ts from 'typescript'

const controls = new Set(['button', 'input', 'textarea', 'select', 'dialog', 'form', 'fieldset', 'summary', 'details'])
const roles = /^(button|checkbox|combobox|dialog|listbox|menu|menuitem|radio|slider|switch|tab|textbox)$/
const allowed = /^(react(?:\/.*)?|react-dom\/client|@acloud\/plugin-sdk(?:\/styles.css)?|lucide-react|@viz-js\/viz|katex(?:\/.*)?|pdfjs-dist(?:\/.*)?|fflate|vite\/client)$/

export function violations(source, filename = 'example.tsx') {
  const tree = ts.createSourceFile(filename, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX)
  const errors = []
  const fail = (node, reason) => errors.push(filename + ':' + (tree.getLineAndCharacterOfPosition(node.getStart()).line + 1) + ' ' + reason)
  function check(node) {
    if (ts.isImportDeclaration(node) || ts.isExportDeclaration(node)) {
      const id = node.moduleSpecifier?.text
      if (id && !id.startsWith('.') && !allowed.test(id)) fail(node, 'Unapproved dependency ' + id)
    }
    if (ts.isJsxOpeningElement(node) || ts.isJsxSelfClosingElement(node)) {
      const tag = node.tagName.getText(tree)
      if (controls.has(tag)) fail(node, 'Use @acloud/plugin-sdk for ' + tag)
      if (/^[a-z]/.test(tag)) {
        for (const attr of node.attributes.properties) {
          if (!ts.isJsxAttribute(attr)) continue
          const key = attr.name.getText(tree)
          if (key === 'role' && roles.test(attr.initializer?.text ?? '')) fail(attr, 'Use a core control for ' + attr.initializer.text)
          if (key === 'onClick' && tag !== 'a') fail(attr, 'Use RowButton or Button instead of clickable ' + tag)
        }
      }
    }
    if (ts.isCallExpression(node) && /(^|\.)createElement$/.test(node.expression.getText(tree)) && controls.has(node.arguments[0]?.text)) {
      fail(node, 'Use a core control')
    }
    ts.forEachChild(node, check)
  }
  check(tree)
  return errors
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const errors = []
  for (const plugin of readdirSync('plugins')) {
    const dir = join('plugins', plugin, 'web', 'src')
    if (!readdirSync(join('plugins', plugin)).includes('web')) continue
    for (const file of readdirSync(dir, { recursive: true })) {
      if (!/\.[jt]sx?$/.test(file)) continue
      const path = join(dir, file)
      errors.push(...violations(readFileSync(path, 'utf8'), path))
    }
  }
  if (errors.length) {
    console.error(errors.join('\n'))
    process.exitCode = 1
  } else console.log('All plugin controls passed the core UI check')
}
