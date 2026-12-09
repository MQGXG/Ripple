import { ref } from 'vue'

/**
 * 自绘标题栏中央显示的页面标题。
 * 页面在挂载期间写入当前作品名，卸载时清空，空值回退到品牌名。
 */
const appTitle = ref('')

export function useAppTitle() {
  return appTitle
}
