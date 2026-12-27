import { expect, test } from 'vitest'
import { openPage } from '@a-cloud/ui/testing'
import './index.tsx'
import { branchName } from './issue-code.tsx'
import { config, detail, frame, panel, project } from './samples.ts'

const item = (id: number, kind: string, reference: string, state: string, at: number, url = 'https://git.example/1') => ({ id, kind, reference, title: `${kind} ${id}`, url, state, author: 'Nele Kai', at })
type Item = ReturnType<typeof item>
const shown = (code: Item[], codePlaces = [{ kind: 'git', page: 'https://git.example/harbour/web', creates: false }]) => ({ view: 'ProjectIssue', data: { frame, project, packed: false, panel: { ...panel, detail: { ...detail, code, codePlaces } } } })

test('an issue lists its pull request first, then builds, branches and commits, six at first', async () => {
  const commits = [1, 2, 3, 4, 5].map((id) => item(id, 'commit', `abcdef12345${id}`, '', id))
  const page = await openPage(shown([...commits, item(8, 'build', 'a/b#Tests#main', 'failed', 9, ''), item(9, 'pull', 'a/b#41', 'open', 3)]))
  const rows = () => page.find('List', 'Development').children.map((id) => page.all('ListItem').find((row) => row.id === id)!)
  expect(rows().map(({ props }) => props.title)).toEqual(['pull 9', 'build 8', 'commit 5', 'commit 4', 'commit 3', 'commit 2'])
  expect(rows()[0]!.props.leading).toEqual([{ kind: 'text', text: '#41', tone: 'muted' }])
  expect(rows()[1]!.props.trailing).toEqual([{ kind: 'chip', label: 'Failed', signal: 'red' }])
  expect(rows()[1]!.props.to).toBeUndefined()
  await page.press(page.find('Button', 'Show all (7)'))
  expect(rows()).toHaveLength(7)
  page.close()
})

test('a project without a connection says nothing about development, one with it tells how', async () => {
  const without = await openPage(shown([], []))
  const said = (page: Awaited<ReturnType<typeof openPage>>) => page.all('Text').map((node) => node.children.join(''))
  expect(said(without)).not.toContain('Development')
  without.close()
  const page = await openPage(shown([]))
  expect(said(page)).toContain('Name WEB-1 in a branch, a commit or a pull request, and it shows up here.')
  page.close()
})

test('the name of a branch is the key and the plain summary', () => {
  expect(branchName('HARB-6', 'Größe & Preis: Übergabe')).toBe('HARB-6-groesse-preis-uebergabe')
  expect(branchName('HARB-6', '波止場')).toBe('HARB-6')
  expect(branchName('HARB-6', 'rope '.repeat(40)).length).toBeLessThanOrEqual(60)
})

test('an administrator connects a repository and sees address and secret once', async () => {
  const own = { from: null, key: null, with: [], hidden: 0 }
  const data = { frame, project, config, boards: [], rules: [], runs: [], forms: [], shared: own, days_off: { weekdays: [], dates: [] }, drawing: {}, people: [], sources: [{ kind: 'gitlab', repository: 'harbour/web', openedAt: 1, heardAt: null, creates: false }] }
  const page = await openPage({ view: 'ProjectSettings', data, visit: ({ method }) => (method === 'post' ? { value: { url: 'https://cloud.example/hooks/projects/abc', secret: 'only-once' } } : {}) })
  await page.fire(page.find('Tabs', 'Settings'), 'change', 'code')
  expect(page.find('ListItem', 'GitLab').props.description).toBe('harbour/web · Nothing heard yet')
  await page.press(page.find('ListItem', 'GitHub, Gitea or Forgejo'))
  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/WEB/sources', data: { kind: 'git' } })
  expect(page.all('Property').map(({ props }) => props.copy)).toEqual(expect.arrayContaining(['https://cloud.example/hooks/projects/abc', 'only-once']))
  await page.press(page.find('Button', 'Done'))
  expect(page.all('Property')).toHaveLength(0)
  await page.fire(page.find('ListItem', 'GitLab'), 'action', 'close')
  await page.press(page.find('Button', 'Disconnect'))
  expect(page.visits.at(-1)).toMatchObject({ method: 'delete', path: '/WEB/sources/gitlab' })
  page.close()
})

test('a rule sends a web request to a server that was entered', async () => {
  const own = { from: null, key: null, with: [], hidden: 0 }
  const data = { frame, project, config, boards: [], rules: [], runs: [], forms: [], shared: own, days_off: { weekdays: [], dates: [] }, drawing: {}, people: [], sources: [], servers: ['hooks.example.org'] }
  const page = await openPage({ view: 'ProjectSettings', data, visit: () => ({}) })
  await page.fire(page.find('Tabs', 'Settings'), 'change', 'rules')
  await page.press(page.find('ListItem', 'Finish an issue when its pull request is merged'))
  await page.change(page.find('Select', 'Then'), 'web')
  const save = () => page.find('Button', 'Save')
  expect(save().props.disabled).toBe(true)
  await page.change(page.find('Select', 'Server'), 'hooks.example.org')
  await page.change(page.find('TextField', 'Path'), '/chat')
  await page.change(page.find('TextField', 'Content (JSON)'), '{"text": "{key}"}')
  await page.change(page.find('TextField', 'Headers'), 'X-Team: harbour')
  expect(save().props.disabled).toBeFalsy()
  await page.fire(page.find('Form', 'New rule'), 'submit', null)
  const sent = page.visits.findLast((one) => !one.call && one.method !== 'get')?.data as { rule: { event: string; steps: { actions: { kind: string; argument: string }[] }[] } }
  expect(sent.rule.event).toBe('pullMerged')
  const action = sent.rule.steps[0]!.actions[0]!
  expect([action.kind, JSON.parse(action.argument)]).toEqual(['web', { to: 'hooks.example.org', method: 'POST', path: '/chat', body: '{"text": "{key}"}', headers: 'X-Team: harbour' }])
  page.close()
})

test('a branch begins on the page of the repository until there is one', async () => {
  const name = branchName(detail.issue.key, detail.issue.summary)
  const begins = (page: Awaited<ReturnType<typeof openPage>>) => page.all('Button').filter(({ children }) => children.join('') === 'Create branch').map(({ props }) => props.to)
  const page = await openPage(shown([], [{ kind: 'gitlab', page: 'https://lab.example/harbour/web', creates: false }]))
  expect(begins(page)).toEqual([`https://lab.example/harbour/web/-/branches/new?branch_name=${name}`])
  expect(page.find('IconButton', 'Copy branch name').props.copy).toBe(name)
  page.close()
  const other = await openPage(shown([]))
  expect(begins(other)).toEqual(['https://git.example/harbour/web/branches'])
  other.close()
  for (const data of [shown([item(1, 'branch', 'harbour/web#x', 'open', 1)]), shown([], [{ kind: 'git', page: '', creates: false }])]) {
    const without = await openPage(data)
    expect(begins(without)).toEqual([])
    without.close()
  }
})

test('with a key the branch is created here, and a refusal keeps what was typed', async () => {
  let refused = true
  const page = await openPage({ ...shown([], [{ kind: 'git', page: 'https://github.com/harbour/web', creates: true }]), visit: () => (refused ? { errors: { form: 'This branch exists already.' } } : {}) })
  await page.press(page.find('Button', 'Create branch'))
  const name = page.find('TextField', 'Name of the branch')
  expect(name.props.value).toBe(branchName(detail.issue.key, detail.issue.summary))
  await page.change(name, 'WEB-1-lamp')
  await page.change(page.find('TextField', 'Start from'), 'release/1')
  const form = () => page.all('Form').find((one) => one.children.includes(page.find('TextField', 'Name of the branch').id))!
  const send = () => page.fire(form(), 'submit', null)
  await send()
  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/issues/1/branch', data: { kind: 'git', name: 'WEB-1-lamp', from: 'release/1' } })
  expect(form().props.error).toBe('This branch exists already.')
  expect(page.find('TextField', 'Name of the branch').props.value).toBe('WEB-1-lamp')
  refused = false
  await send()
  expect(page.all('Dialog').filter(({ props }) => props.open && props.title === 'Create branch')).toEqual([])
  page.close()
})

test('the settings say what is missing before branches can be created', async () => {
  const own = { from: null, key: null, with: [], hidden: 0 }
  const source = { kind: 'gitlab', repository: 'harbour/web', openedAt: 1, heardAt: 2 }
  for (const creates of [false, true]) {
    const data = { frame, project, config, boards: [], rules: [], runs: [], forms: [], shared: own, days_off: { weekdays: [], dates: [] }, drawing: {}, people: [], sources: [{ ...source, creates }] }
    const page = await openPage({ view: 'ProjectSettings', data })
    await page.fire(page.find('Tabs', 'Settings'), 'change', 'code')
    expect(page.all('Text').some(({ children }) => children.join('').includes('entered a key for harbour/web'))).toBe(!creates)
    page.close()
  }
})
