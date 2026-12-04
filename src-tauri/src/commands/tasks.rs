use tauri::State;

use crate::app::state::AppState;
use crate::application::tasks::task::TaskSnapshot;

#[tauri::command]
pub fn tasks_list(state: State<'_, AppState>) -> Vec<TaskSnapshot> {
    state.tasks.list()
}
