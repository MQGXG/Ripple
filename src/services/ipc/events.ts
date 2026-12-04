import { listen, type UnlistenFn } from '@tauri-apps/api/event'

export const TaskEvents = {
  progress: 'task://progress',
  completed: 'task://completed',
  failed: 'task://failed',
} as const

export interface TaskProgressEvent {
  taskId: string
  kind: string
  processed: number
  total: number | null
  message: string | null
}

export interface TaskCompletedEvent {
  taskId: string
  kind: string
}

export interface TaskFailedEvent {
  taskId: string
  kind: string
  code: string
  message: string
}

export function onTaskProgress(
  handler: (payload: TaskProgressEvent) => void,
): Promise<UnlistenFn> {
  return listen<TaskProgressEvent>(TaskEvents.progress, (event) => handler(event.payload))
}

export function onTaskCompleted(
  handler: (payload: TaskCompletedEvent) => void,
): Promise<UnlistenFn> {
  return listen<TaskCompletedEvent>(TaskEvents.completed, (event) => handler(event.payload))
}

export function onTaskFailed(handler: (payload: TaskFailedEvent) => void): Promise<UnlistenFn> {
  return listen<TaskFailedEvent>(TaskEvents.failed, (event) => handler(event.payload))
}
