import fs from 'node:fs'
import path from 'node:path'

/**
 * 层依赖守卫：只做静态扫描，不修改任何文件。
 *
 * 默认输出报告并以 0 退出；设置 STRICT_LAYERS=1 后，发现错误时以 1 退出。
 * 前端平台适配目前只提示，不阻断，便于逐步把 Tauri API 收敛到平台层。
 */

const repoRoot = process.cwd()
const rustRoot = path.join(repoRoot, 'src-tauri', 'src')
const frontendRoot = path.join(repoRoot, 'src')

const errors = []
const warnings = []
const seenWarnings = new Set()

function relative(full) {
  return path.relative(repoRoot, full).split(path.sep).join('/')
}

function walk(directory, onFile) {
  if (!fs.existsSync(directory)) return

  for (const entry of fs.readdirSync(directory, { withFileTypes: true })) {
    const full = path.join(directory, entry.name)

    if (entry.isDirectory()) {
      walk(full, onFile)
      continue
    }

    onFile(full)
  }
}

function addWarning(key, message) {
  if (seenWarnings.has(key)) return

  seenWarnings.add(key)
  warnings.push(message)
}

function scanRust(rule) {
  walk(rule.root, (full) => {
    if (!full.endsWith('.rs')) return

    const lines = fs.readFileSync(full, 'utf8').split('\n')

    lines.forEach((line, index) => {
      if (!rule.pattern.test(line)) return

      const message = `${relative(full)}:${index + 1} ${rule.label}：${line.trim()}`

      if (rule.severity === 'error') errors.push(message)
      else warnings.push(message)
    })
  })
}

const rustRules = [
  {
    root: path.join(rustRoot, 'domain'),
    label: 'domain 不得依赖 Tauri 或 SQLx',
    pattern: /\btauri\b|\bsqlx\b/,
    severity: 'error',
  },
  {
    root: path.join(rustRoot, 'application'),
    label: 'application 不得依赖 Tauri',
    pattern: /\btauri\b/,
    severity: 'error',
  },
  {
    root: path.join(rustRoot, 'commands'),
    label: 'command 不得直接使用 SQLx',
    pattern: /\bsqlx::/,
    severity: 'error',
  },
  {
    root: path.join(rustRoot, 'commands'),
    label: 'command 不得直接使用 Repository',
    pattern: /\bRepository\b|\brepositories\b/,
    severity: 'error',
  },
]

for (const rule of rustRules) {
  scanRust(rule)
}

// 5. SQL 只允许出现在 infrastructure/database/repositories。
// application 中的内联测试会直接写 SQL，因此跳过 `_tests.rs` 与 `#[cfg(test)]` 之后的内容。
const applicationRoot = path.join(rustRoot, 'application')

walk(applicationRoot, (full) => {
  if (!full.endsWith('.rs')) return
  if (full.endsWith('_tests.rs') || path.basename(full) === 'tests.rs') return

  const lines = fs.readFileSync(full, 'utf8').split('\n')
  const testStart = lines.findIndex((line) => /^\s*#\[cfg\(test\)\]/.test(line))
  const end = testStart === -1 ? lines.length : testStart

  for (let index = 0; index < end; index += 1) {
    if (/\bsqlx::query/.test(lines[index])) {
      errors.push(
        `${relative(full)}:${index + 1} application 层不得直接编写 SQL，请下沉到 infrastructure/database/repositories`,
      )
    }
  }
})

// 前端平台适配提示：目前只报告，不阻断。
const frontendAllow = ['src/services/ipc/', 'src/app/composables/', 'src/platform/']

walk(frontendRoot, (full) => {
  if (!/\.(ts|vue)$/.test(full)) return

  const rel = relative(full)
  const content = fs.readFileSync(full, 'utf8')

  if (
    !frontendAllow.some((prefix) => rel.startsWith(prefix)) &&
    /from\s+['"]@tauri-apps\//.test(content)
  ) {
    addWarning(
      `${rel}:tauri`,
      `${rel} 直接导入 @tauri-apps/*，建议收敛到 src/platform/ 或 feature service`,
    )
  }

  const isPage =
    (rel.startsWith('src/features/') && rel.includes('/pages/')) || rel.startsWith('src/pages/')

  if (isPage && /\binvokeCommand\s*(?:<[^>]*>)?\s*\(/.test(content)) {
    addWarning(`${rel}:invoke`, `${rel} 页面直接调用 invokeCommand，建议收敛到 feature service`)
  }
})

if (errors.length > 0) {
  console.error(`层错误（${errors.length}）：`)
  for (const error of errors) console.error(`- ${error}`)
}

if (warnings.length > 0) {
  console.warn(`平台适配提示（${warnings.length}）：`)
  for (const warning of warnings) console.warn(`- ${warning}`)
}

if (errors.length === 0 && warnings.length === 0) {
  console.log('层检查通过：domain / application / command 边界与前端平台适配均无提示。')
  process.exit(0)
}

console.log(`层检查完成：${errors.length} 个错误，${warnings.length} 个提示。`)

if (errors.length > 0 && process.env.STRICT_LAYERS === '1') {
  process.exit(1)
}
