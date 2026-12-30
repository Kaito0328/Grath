// Run from web-app. Only instrument the test process, never rewrite wasm-pack output.
import { readFileSync, readdirSync, mkdtempSync, rmSync, existsSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { load } from 'js-yaml'
import { startVitest } from 'vitest/node'

const read = path => readFileSync(path, 'utf8')
const rust = '../rust-crate'
const sdk = 'generated/client-sdk'
const modules = read(rust + '/wasm/src/lib.rs')
const manual = new Map()
for (const [, name] of modules.matchAll(/^pub mod (\w+);/gm)) {
  const source = read(`${rust}/wasm/src/${name}.rs`)
  if (source.startsWith('// --- Auto-generated')) continue
  const functions = []
  for (const [, alias, fn] of source.matchAll(/#\[wasm_bindgen(?:\(js_name\s*=\s*(\w+)\))?\]\s*pub fn (\w+)\(/g)) {
    functions.push(alias ?? fn)
  }
  if (functions.length) manual.set(name, functions)
}

const targets = new Set([...manual.values()].flat())
if (!targets.size) throw Error('No manual WASM bindings found')
const instrumented = new Set()
const temp = mkdtempSync(join(tmpdir(), 'grath-wasm-'))
const trace = join(temp, 'calls')
const plugin = {
  name: 'trace-wasm-exports',
  enforce: 'pre',
  transform(code, id) {
    if (!id.endsWith('/wasm_lib_bg.js')) return
    const traced = code.replace(/^export function (\w+)\([^)]*\) \{/gm,
      (header, name) => {
        if (!targets.has(name)) return header
        instrumented.add(name)
        return header + `recordWasmCall(${JSON.stringify(name)});`
      })
    return `import { appendFileSync } from "node:fs";
      const seen = new Set();
      function recordWasmCall(name) {
        if (!seen.has(name)) appendFileSync(${JSON.stringify(trace)}, name + "\\n");
        seen.add(name);
      }
      ${traced}`
  },
}

let ctx
try {
  ctx = await startVitest('test', [sdk + '/src/tests'], { watch: false }, { plugins: [plugin] })
  const tests = ctx?.state.getFiles().flatMap(file => file.tasks) ?? []
  const actual = new Map()
  function count(task, crate) {
    if (task.type === 'suite') {
      const group = task.name.match(/^(\S+) wasm integration$/)
      for (const child of task.tasks) count(child, group?.[1] ?? crate)
    } else if (task.result?.state === 'pass') {
      const key = crate + '/' + task.suite.name
      actual.set(key, (actual.get(key) ?? 0) + 1)
    }
  }
  for (const task of tests) count(task)
  if (!actual.size || !existsSync(trace)) throw Error('Generated tests or WASM trace missing')

  const cases = rust + '/integration-tests/test_cases'
  const rows = []
  let mismatches = 0
  function mismatch(...message) {
    mismatches++
    console.warn(...message)
  }
  for (const file of readdirSync(cases).filter(file => file.endsWith('.yml'))) {
    const crate = file.slice(0, -4)
    if (!existsSync(rust + '/crates/' + crate + '/Cargo.toml')) {
      console.log('Excluded non-crate YAML:', file)
      continue
    }
    const expected = new Map()
    for (const item of load(read(join(cases, file)))) {
      const key = item.function
      expected.set(key, (expected.get(key) ?? 0) + 1)
    }
    const runner = read(rust + '/integration-tests/tests/common/runner_' + crate.replaceAll('-', '_') + '.rs')
    let yaml = 0, ts = 0
    for (const [key, total] of expected) {
      const id = crate + '/' + key
      const hits = actual.get(id) ?? 0
      if (hits !== total) mismatch('YAML / TS mismatch:', id, total, hits)
      if (!runner.includes('"' + key + '" =>')) mismatch('Missing Rust dispatch:', id)
      yaml += total
      ts += hits
      actual.delete(id)
    }
    rows.push({ crate, functions: expected.size, yaml, ts })
  }
  for (const key of actual.keys()) mismatch('Unexpected TS suite:', key)
  console.table(rows)
  console.log('YAML cases:', rows.reduce((n, row) => n + row.yaml, 0),
    'matched TS cases:', rows.reduce((n, row) => n + row.ts, 0))
  if (mismatches && process.argv.includes('--strict')) process.exitCode = 1

  const called = new Set(read(trace).trim().split('\n'))
  const exports = new Set([...read(sdk + '/wasm-pkg/wasm_lib.d.ts').matchAll(/^export function (\w+)\(/gm)].map(m => m[1]))
  for (const [name, fns] of manual) {
    const missing = fns.filter(fn => !exports.has(fn) || !instrumented.has(fn))
    if (missing.length) throw Error('Missing exports or trace points: ' + missing.join(', '))
    const uncovered = fns.filter(fn => !called.has(fn))
    console.log(name, fns.length - uncovered.length, '/', fns.length, 'not called:', uncovered.join(', '))
  }
  console.log('Manual WASM functions reached:', called.size, '/', targets.size)
} finally {
  await ctx?.close()
  rmSync(temp, { recursive: true, force: true })
}
