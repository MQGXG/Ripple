/**
 * 顺序执行批量操作，避免同时发起大量 IPC 与数据库事务。
 * 单项失败不会中断后续操作；返回失败数量。
 */
export async function runBatchSequential(
  ids: string[],
  operation: (id: string) => Promise<unknown>,
): Promise<number> {
  let failed = 0

  for (const id of ids) {
    try {
      await operation(id)
    } catch {
      failed += 1
    }
  }

  return failed
}
