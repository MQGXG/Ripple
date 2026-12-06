import type { ReaderContentStyle } from './readerTypes'

const FONT_STACKS = {
  sans: "'Segoe UI', 'Microsoft YaHei', 'PingFang SC', 'Noto Sans SC', system-ui, sans-serif",
  serif: "'Songti SC', 'Noto Serif SC', 'Source Han Serif SC', SimSun, serif",
  mono: "'Cascadia Code', 'JetBrains Mono', Consolas, 'Noto Sans Mono CJK SC', monospace",
} as const

export type ReaderFontFamily = keyof typeof FONT_STACKS

export function readerFontStack(family: ReaderFontFamily): string {
  return FONT_STACKS[family]
}

/**
 * epub.js iframe 是独立文档，页面 token 不会自动穿透。
 * 这里生成最小样式，背景、正文、标题、链接、选区和排版一起注入。
 */
export function buildEpubReaderCss(style: ReaderContentStyle): string {
  return `
html, body {
  background-color: ${style.transparentBackground ? 'transparent' : style.background} !important;
  color: ${style.text} !important;
  ${style.hideScrollbar ? 'scrollbar-width: none !important;' : ''}
}
body {
  ${style.overrideBookFont ? `font-family: ${style.fontFamily} !important;` : ''}
  font-size: ${style.fontSize}px !important;
  font-weight: ${style.fontWeight} !important;
  letter-spacing: ${style.letterSpacing}px !important;
  word-spacing: ${style.wordSpacing}px !important;
  line-height: ${style.lineHeight} !important;
  text-align: ${style.textAlign} !important;
  max-width: ${style.pageWidth}px !important;
  margin-left: auto !important;
  margin-right: auto !important;
  padding-top: ${style.topInset}px !important;
  padding-bottom: ${style.bottomInset}px !important;
  padding-left: ${style.horizontalInset}px !important;
  padding-right: ${style.horizontalInset}px !important;
  box-sizing: border-box !important;
  ${style.cjkWrapOptimize ? 'overflow-wrap: break-word !important; line-break: strict !important;' : ''}
}
p, blockquote, li, dd, dt {
  margin-bottom: ${style.paragraphSpacing}em !important;
}
p, blockquote, dd {
  text-indent: ${style.firstLineIndent}em !important;
}
h1, h2, h3, h4, h5, h6 {
  color: ${style.heading} !important;
}
a {
  color: ${style.accent} !important;
}
::selection {
  background: ${style.selection} !important;
  color: inherit !important;
}
img, svg, video {
  max-width: 100% !important;
  height: auto !important;
}
${style.hideScrollbar ? '::-webkit-scrollbar { width: 0 !important; height: 0 !important; display: none !important; }' : ''}
`.trim()
}
