use tauri::State;

use crate::app::state::AppState;
use crate::application::stats::{ReadingStatsService, RecordReadingSessionInput};
use crate::application::writing_stats::{RecordWritingSessionInput, WritingStatsService};
use crate::dto::stats::{
    ReadingGoalDto, ReadingStatsDto, RecordReadingSessionInputDto, RecordWritingSessionInputDto,
    SetReadingGoalsInputDto, WritingStatsDto,
};
use crate::error::AppError;

#[tauri::command]
pub async fn reading_session_record(
    state: State<'_, AppState>,
    input: RecordReadingSessionInputDto,
) -> Result<(), AppError> {
    ReadingStatsService::new(&state.pool)
        .record(RecordReadingSessionInput {
            book_id: input.book_id,
            started_at: input.started_at,
            ended_at: input.ended_at,
            duration_seconds: input.duration_seconds,
            characters_read: input.characters_read,
            pages_read: input.pages_read,
        })
        .await
}

#[tauri::command]
pub async fn reading_stats_get(state: State<'_, AppState>) -> Result<ReadingStatsDto, AppError> {
    ReadingStatsService::new(&state.pool)
        .get()
        .await
        .map(ReadingStatsDto::from)
}

#[tauri::command]
pub async fn reading_goals_set(
    state: State<'_, AppState>,
    input: SetReadingGoalsInputDto,
) -> Result<Vec<ReadingGoalDto>, AppError> {
    let goals = input
        .goals
        .into_iter()
        .map(|goal| (goal.period, goal.target_seconds))
        .collect();

    ReadingStatsService::new(&state.pool)
        .set_goals(goals)
        .await
        .map(|goals| {
            goals
                .into_iter()
                .map(|goal| ReadingGoalDto {
                    period: goal.period,
                    target_seconds: goal.target_seconds,
                })
                .collect()
        })
}

#[tauri::command]
pub async fn writing_session_record(
    state: State<'_, AppState>,
    input: RecordWritingSessionInputDto,
) -> Result<(), AppError> {
    WritingStatsService::new(&state.pool)
        .record(RecordWritingSessionInput {
            document_id: input.document_id,
            started_at: input.started_at,
            ended_at: input.ended_at,
            duration_seconds: input.duration_seconds,
            characters_written: input.characters_written,
        })
        .await
}

#[tauri::command]
pub async fn writing_stats_get(state: State<'_, AppState>) -> Result<WritingStatsDto, AppError> {
    WritingStatsService::new(&state.pool)
        .get()
        .await
        .map(WritingStatsDto::from)
}
