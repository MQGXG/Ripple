import fs from 'node:fs'
import path from 'node:path'

/**
 * 结构守卫：只做静态扫描，不修改任何文件。
 *
 * 默认只输出报告并以 0 退出；设置 STRICT_STRUCTURE=1 后，发现错误时以 1 退出，
 * 供后续阶段接入 CI 阻断。
 */

const repoRoot = process.cwd()
const frontendRoot = path.join(repoRoot, 'src')
const rustRoot = path.join(repoRoot, 'src-tauri', 'src')

const VUE_LINE_LIMIT = 1500
const RUST_LINE_LIMIT = 800

const errors = []
const warnings = []

function relative(full) {
  return path.relative(repoRoot, full).split(path.sep).join('/')
}

function countLines(full) {
  return fs.readFileSync(full, 'utf8').split('\n').length
}

function walk(directory, onFile, onDirectory) {
  if (!fs.existsSync(directory)) return

  for (const entry of fs.readdirSync(directory, { withFileTypes: true })) {
    const full = path.join(directory, entry.name)

    if (entry.isDirectory()) {
      onDirectory?.(full)
      walk(full, onFile, onDirectory)
      continue
    }

    onFile?.(full)
  }
}

// 1. 同名 .rs 与目录并存，会误导模块归属，并让未来拆子模块时必须移动文件。
walk(rustRoot, (full) => {
  if (!full.endsWith('.rs')) return

  const name = path.basename(full, '.rs')

  // mod.rs / main.rs / lib.rs 不是"模块名.rs"，不参与同名检查。
  if (name === 'mod' || name === 'main' || name === 'lib') return

  const sibling = path.join(path.dirname(full), name)

  if (fs.existsSync(sibling) && fs.statSync(sibling).isDirectory()) {
    errors.push(`同名文件与目录并存：${relative(full)} 与 ${relative(sibling)}/`)
  }
})

// 2. 单文件过长，提示拆分。
walk(frontendRoot, (full) => {
  if (!full.endsWith('.vue')) return

  const lines = countLines(full)

  if (lines > VUE_LINE_LIMIT) {
    warnings.push(`Vue 文件 ${lines} 行（阈值 ${VUE_LINE_LIMIT}）：${relative(full)}`)
  }
})

walk(rustRoot, (full) => {
  if (!full.endsWith('.rs')) return

  const lines = countLines(full)

  if (lines > RUST_LINE_LIMIT) {
    warnings.push(`Rust 文件 ${lines} 行（阈值 ${RUST_LINE_LIMIT}）：${relative(full)}`)
  }
})

// 3. 页面与组件不得绕过 services/ipc 直接调用 invoke。
const invokeAllow = new Set(['src/services/ipc/invoke.ts'])
const invokePattern = /\binvoke(?:<[^>]*>)?\s*\(/

walk(frontendRoot, (full) => {
  if (!/\.(ts|vue)$/.test(full)) return

  const rel = relative(full)
  const scoped = rel.startsWith('src/features/') || rel.startsWith('src/components/')

  if (!scoped || invokeAllow.has(rel)) return

  if (invokePattern.test(fs.readFileSync(full, 'utf8'))) {
    errors.push(`页面/组件直接调用 invoke：${rel}`)
  }
})

// 4. 空目录（完全为空或仅含 .gitkeep）不承载实现，属于结构噪音。
function checkEmpty(directory) {
  const entries = fs.readdirSync(directory)

  if (entries.length === 0 || (entries.length === 1 && entries[0] === '.gitkeep')) {
    warnings.push(`空目录：${relative(directory)}/`)
  }
}

walk(frontendRoot, undefined, checkEmpty)
walk(rustRoot, undefined, checkEmpty)

if (errors.length > 0) {
  console.error(`结构错误（${errors.length}）：`)
  for (const error of errors) console.error(`- ${error}`)
}

if (warnings.length > 0) {
  console.warn(`结构提示（${warnings.length}）：`)
  for (const warning of warnings) console.warn(`- ${warning}`)
}

if (errors.length === 0 && warnings.length === 0) {
  console.log('结构检查通过：没有同名冲突、超长文件、直接 invoke 或空目录。')
  process.exit(0)
}

console.log(`结构检查完成：${errors.length} 个错误，${warnings.length} 个提示。`)

if (errors.length > 0 && process.env.STRICT_STRUCTURE === '1') {
  process.exit(1)
}
