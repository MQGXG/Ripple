// 构建 Windows 品牌化安装包（Tauri 应用编译 + Inno Setup 7 编译）。
// 用法：
//   node scripts/build-installer.mjs             完整构建
//   node scripts/build-installer.mjs --skip-build 复用已有 ripple.exe，仅重新编译安装包
import { existsSync, mkdirSync, readFileSync, statSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const rootDir = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const args = new Set(process.argv.slice(2));
const skipBuild = args.has('--skip-build');

function fail(message) {
  console.error(`构建失败：${message}`);
  process.exit(1);
}

// 版本三处必须一致，避免安装包版本与应用版本漂移。
const packageVersion = JSON.parse(readFileSync(join(rootDir, 'package.json'), 'utf8')).version;
const tauriVersion = JSON.parse(readFileSync(join(rootDir, 'src-tauri/tauri.conf.json'), 'utf8')).version;
const cargoToml = readFileSync(join(rootDir, 'src-tauri/Cargo.toml'), 'utf8');
const cargoVersion = cargoToml.match(/^version\s*=\s*"([^"]+)"/m)?.[1];
if (!packageVersion || packageVersion !== tauriVersion || packageVersion !== cargoVersion) {
  fail(`版本号不一致：package.json=${packageVersion}，tauri.conf.json=${tauriVersion}，Cargo.toml=${cargoVersion}`);
}

function resolveIscc() {
  // 安装脚本使用 Inno Setup 7 的 WizardBackImageFile 与 stellar 样式，6.x 无法编译。
  const candidates = [
    process.env.INNO_SETUP_ISCC,
    'C:\\Program Files\\Inno Setup 7\\ISCC.exe',
    'C:\\Program Files (x86)\\Inno Setup 7\\ISCC.exe',
  ].filter(Boolean);
  return candidates.find((candidate) => existsSync(candidate));
}

function run(command, commandArgs) {
  const result = spawnSync(command, commandArgs, {
    cwd: rootDir,
    stdio: 'inherit',
  });
  if (result.error) {
    fail(`${command} 无法启动：${result.error.message}`);
  }
  if (result.status !== 0) {
    fail(`${command} ${commandArgs.join(' ')} 退出码 ${result.status}`);
  }
}

function runPnpm(pnpmArgs) {
  if (process.platform === 'win32') {
    // Windows 下 pnpm 是 .cmd 脚本，需通过 cmd.exe 调用；单字符串参数避免 shell:true 的注入告警。
    run(process.env.ComSpec || 'cmd.exe', ['/d', '/s', '/c', `pnpm ${pnpmArgs.join(' ')}`]);
  } else {
    run('pnpm', pnpmArgs);
  }
}

const exePath = join(rootDir, 'src-tauri/target/release/ripple.exe');
if (!skipBuild) {
  console.log('[1/2] 编译 Tauri 应用（pnpm tauri build --no-bundle）...');
  runPnpm(['tauri', 'build', '--no-bundle']);
} else {
  console.log('[1/2] 跳过应用编译（--skip-build）');
}
if (!existsSync(exePath)) {
  fail(`未找到应用可执行文件：${exePath}。请先执行 pnpm tauri build --no-bundle。`);
}

const requiredFiles = ['src-tauri/LICENSE', 'THIRD_PARTY_NOTICES.md', 'src-tauri/installer/assets/wizard-back.png', 'src-tauri/installer/assets/wizard-small.png', 'src-tauri/installer/assets/wizard-side.png'];
for (const file of requiredFiles) {
  if (!existsSync(join(rootDir, file))) fail(`缺少安装包资源：${file}`);
}

const iscc = resolveIscc();
if (!iscc) {
  fail('未找到 Inno Setup 7 编译器 ISCC.exe。请安装 Inno Setup 7，或设置环境变量 INNO_SETUP_ISCC 指向 ISCC.exe。');
}

// Vite 的前端构建默认清空 dist/，安装包放到 build/installer 避免被后续 pnpm build 删除。
const outputDir = join(rootDir, 'build/installer');
mkdirSync(outputDir, { recursive: true });
const issPath = join(rootDir, 'src-tauri/installer/Ripple.iss');

console.log(`[2/2] 编译安装包（${iscc}）...`);
// ISCC.exe 路径可能包含空格，直接以可执行文件启动，避免经过 cmd 解析时拆断路径。
run(iscc, ['/Qp', `/DAppVersion=${packageVersion}`, issPath]);

const installerPath = join(outputDir, `Ripple_${packageVersion}_x64-setup.exe`);
if (!existsSync(installerPath)) {
  fail(`Inno Setup 已完成但未找到安装包：${installerPath}`);
}
const sizeMb = (statSync(installerPath).size / 1024 / 1024).toFixed(2);
console.log(`安装包已生成：${installerPath}（${sizeMb} MB）`);
