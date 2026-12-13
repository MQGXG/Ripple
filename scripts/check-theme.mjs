import fs from 'node:fs'
import path from 'node:path'

const root = path.resolve('src')
const allowHex = new Set([
  'styles/tokens.css',
  'theme/highlightColors.ts',
  'theme/readerPalettes.ts',
  // 码字台独立稿纸配色的基准色板，属于 theme 层，不直接用于页面样式。
  'theme/writerPalettes.ts',
  // 跟随设置 · 外观时的主题色，与 tokens.css 一一对应，属于 theme 层。
  'theme/appPalette.ts',
  // 颜色计算模块需要以基准色推导对比度，属于 theme 层，不直接用于页面样式。
  'theme/colorMath.ts',
  // 浮层派生色的危险色基准，属于 theme 层。
  'theme/chromeVars.ts',
  // 写作稿纸 / 光标的可选色板，属于 theme 层。
  'theme/writerColors.ts',
])
const allowWhite = new Set(['features/reader/services/pdfReader.ts'])

const rules = [
  {
    label: '任意色值（请改用语义 token 或 theme/highlightColors.ts）',
    pattern: /(?:bg|text|border|from|to|via|ring|fill|stroke)-\[#[0-9a-fA-F]{3,8}\]/,
  },
  {
    label: 'Tailwind 默认调色板（请改用 danger / accent 等语义 token）',
    pattern:
      /\b(?:(?:dark|hover|focus|active|disabled|group-hover):)*(?:bg|text|border|from|to|via|ring|fill|stroke|divide)-(?:slate|gray|zinc|neutral|red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose)-\d{2,3}\b/,
  },
  {
    label: '旧品牌别名（请改用 canvas / accent / surface-muted / line）',
    pattern:
      /\b(?:(?:dark|hover|focus|active|disabled|group-hover):)*(?:bg|text|border|from|to|via|ring|fill|stroke|divide)-(?:teal|ivory|mist|stone)\b/,
  },
]

const whiteOrBlack =
  /\b(?:(?:dark|hover|focus|active|disabled|group-hover):)*(?:bg|text|border|from|to|via|ring|fill|stroke|divide)-(?:white|black)\b/

const failures = []

function walk(directory) {
  for (const entry of fs.readdirSync(directory, { withFileTypes: true })) {
    const full = path.join(directory, entry.name)

    if (entry.isDirectory()) {
      walk(full)
      continue
    }

    if (!/\.(vue|ts|css)$/.test(entry.name)) continue

    const relative = path.relative(root, full).split(path.sep).join('/')
    const lines = fs.readFileSync(full, 'utf8').split('\n')

    lines.forEach((line, index) => {
      if (!allowHex.has(relative) && /#[0-9a-fA-F]{3,8}/.test(line)) {
        failures.push(`${relative}:${index + 1} 裸十六进制颜色：${line.trim()}`)
      }

      if (!allowWhite.has(relative) && whiteOrBlack.test(line)) {
        failures.push(`${relative}:${index + 1} 使用 white/black：${line.trim()}`)
      }

      for (const rule of rules) {
        if (rule.pattern.test(line)) {
          failures.push(`${relative}:${index + 1} ${rule.label}：${line.trim()}`)
        }
      }
    })
  }
}

walk(root)

if (failures.length > 0) {
  console.error(`主题检查失败，共 ${failures.length} 处：`)
  for (const failure of failures) console.error(`- ${failure}`)
  process.exit(1)
}

console.log('主题检查通过：没有裸 hex、默认调色板或旧品牌别名。')
