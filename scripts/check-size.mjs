// リポジトリ直下で実行。比較元を省略すると管理対象全体を調べる。
import { execFileSync } from 'node:child_process'
import { lstatSync, readFileSync } from 'node:fs'

const base = process.argv[2]
const git = (...args) => execFileSync('git', args, {
  encoding: 'utf8',
  stdio: ['ignore', 'pipe', 'inherit'],
}).split('\0')
const paths = base
  ? git('diff', '--name-only', '--diff-filter=ACMRT', '-z', base, '--')
  : git('ls-files', '-z')
paths.push(...git('ls-files', '--others', '--exclude-standard', '-z'))

const limit = 300
let count = 0
for (const path of new Set(paths)) {
  if (!/\.(rs|[cm]?[jt]sx?|css|py|sh)$/.test(path)) continue
  if (/^web-app\/(src\/)?generated\/|\.generated\./.test(path)) continue
  if (!lstatSync(path, { throwIfNoEntry: false })?.isFile()) continue
  const source = readFileSync(path, 'utf8')
  if (source.startsWith('// --- Auto-generated')) continue
  const lines = source.split('\n').length - Number(source.endsWith('\n'))
  if (lines <= limit) continue
  count++
  const message = path + ' (' + lines + '行) 責務ごとの分割を検討してください。'
  if (process.env.GITHUB_ACTIONS) {
    const safe = message.replaceAll('%', '%25').replaceAll('\r', '%0D').replaceAll('\n', '%0A')
    console.warn('::warning::' + safe)
  } else console.warn(message)
}
console.log(limit + '行を超える手書きファイル数 ' + count)
