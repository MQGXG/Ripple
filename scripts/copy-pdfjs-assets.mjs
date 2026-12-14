import { cpSync, existsSync, mkdirSync, realpathSync, rmSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

/**
 * 把 pdf.js 运行时资源复制到 public/pdfjs/。
 *
 * pdf.js 渲染中文等 CJK PDF 时必须能按需加载 CMap；标准字体、wasm 与 ICC
 * 配置缺失时，部分 PDF 会退化为空白页面或无法提取文本。资源体积约 3.3 MB，
 * 因此不入库，由 dev / build 前自动生成。
 */
const repoRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const sourceRoot = join(repoRoot, 'node_modules', 'pdfjs-dist')
const targetRoot = join(repoRoot, 'public', 'pdfjs')
const assets = ['cmaps', 'standard_fonts', 'wasm', 'iccs']

if (!existsSync(sourceRoot)) {
  console.error('未找到 node_modules/pdfjs-dist，请先运行 pnpm install。')
  process.exit(1)
}

const realSource = realpathSync(sourceRoot)
rmSync(targetRoot, { recursive: true, force: true })
mkdirSync(targetRoot, { recursive: true })

for (const asset of assets) {
  const from = join(realSource, asset)

  if (!existsSync(from)) {
    console.warn(`跳过不存在的 pdf.js 资源目录：${asset}`)
    continue
  }

  cpSync(from, join(targetRoot, asset), { recursive: true })
}

console.log(`pdf.js 资源已复制到 public/pdfjs/（${assets.join(' / ')}）。`)
