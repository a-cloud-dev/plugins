import { execFileSync } from 'node:child_process'
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'

const revision = '43f06e7bb3e034c4401ad10cf1f747501ffcc63a'
const destination = '.core-ui/' + revision
const marker = destination + '/.ready'
const source = process.env.ACLOUD_CORE
if (!existsSync(marker)) {
  const repository = source || '.core-ui/git'
  mkdirSync(destination, { recursive: true })
  const git = (...args) => execFileSync('git', ['-C', repository, ...args], { maxBuffer: 8 * 1024 * 1024 })
  if (!source) {
    if (!existsSync(repository)) execFileSync('git', ['init', '--bare', '-q', repository])
    git('fetch', '--depth=1', '--filter=blob:none', '--no-tags', 'https://github.com/a-cloud-dev/a.cloud.git', revision)
  }
  const archive = git('archive', revision + ':server/resources', 'js/ui', 'css/global.css', 'css/tokens.css')
  execFileSync('tar', ['-xf', '-', '-C', destination], { input: archive })
  writeFileSync(marker, revision)
}
if (readFileSync(marker, 'utf8') !== revision) throw new Error('Invalid core UI checkout')
writeFileSync('.core-ui/index.ts', ['Disclosure', 'kit/SearchField', 'kit/RowButton', 'kit/ToolbarButton', 'kit/Properties', 'SegmentedControl', 'kit/SegmentedIcons', 'Box', 'Menu', 'Button', 'Dialog', 'Fields', 'Empty', 'Toolbar', 'ToolbarDivider', 'kit/StatusChip', 'shadcn/input'].map(file => "export * from './" + revision + "/js/ui/" + file + "'").join('\n') + '\n')
writeFileSync('.core-ui/theme.css', [
  "@import './" + revision + "/css/global.css' layer(base);",
  "@import './" + revision + "/css/tokens.css';",
  "@source './" + revision + "/js/ui';",
].join('\n') + '\n')
