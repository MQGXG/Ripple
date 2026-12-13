use serde::de::DeserializeOwned;

use crate::dto::annotation::HighlightDto;
use crate::dto::app::AppInfoDto;
use crate::dto::appearance::AppearanceBackgroundDto;
use crate::dto::book::{BookChapterDto, BookDetailDto, BookFileDto, BookGroupsDto, BookSummaryDto};
use crate::dto::bookmark::BookmarkDto;
use crate::dto::document::{
    DocumentAssetDto, DocumentDetailDto, DocumentFolderDeleteDto, DocumentFolderDto,
    DocumentSummaryDto, DocumentVersionSummaryDto, MarkdownExportResultDto, MarkdownFileDto,
};
use crate::dto::excerpt::ExcerptDto;
use crate::dto::memo::{MemoDetailDto, MemoListDto};
use crate::dto::note::NoteDto;
use crate::dto::reader_note::ReaderNoteDto;
use crate::dto::settings::SettingsValuesDto;
use crate::dto::system::{LibraryMigrationDto, StorageInfoDto, SystemMigrationDto};
use crate::dto::tag::TagUsageDto;
use crate::dto::term_highlight::{ContentColorSettingsDto, TermHighlightDto};
use crate::dto::writer_background::WriterBackgroundDto;

fn parse<T: DeserializeOwned>(raw: &str) -> T {
    serde_json::from_str(raw).expect("fixture should deserialize into the DTO")
}

#[test]
fn app_info_fixture_matches_dto() {
    let _: AppInfoDto = parse(include_str!("../../../tests/fixtures/ipc/app_info.json"));
}

#[test]
fn storage_info_fixture_matches_dto() {
    let _: StorageInfoDto = parse(include_str!(
        "../../../tests/fixtures/ipc/storage_info.json"
    ));
}

#[test]
fn library_migration_fixture_matches_dto() {
    let _: LibraryMigrationDto = parse(include_str!(
        "../../../tests/fixtures/ipc/library_migration.json"
    ));
}

#[test]
fn system_migration_fixture_matches_dto() {
    let _: SystemMigrationDto = parse(include_str!(
        "../../../tests/fixtures/ipc/system_migration.json"
    ));
}

#[test]
fn book_summary_fixture_matches_dto() {
    let _: Vec<BookSummaryDto> = parse(include_str!(
        "../../../tests/fixtures/ipc/book_summary_list.json"
    ));
}

#[test]
fn book_detail_fixture_matches_dto() {
    let _: BookDetailDto = parse(include_str!("../../../tests/fixtures/ipc/book_detail.json"));
}

#[test]
fn book_chapter_fixture_matches_dto() {
    let _: Vec<BookChapterDto> = parse(include_str!(
        "../../../tests/fixtures/ipc/book_chapter_list.json"
    ));
}

#[test]
fn book_file_fixture_matches_dto() {
    let _: Vec<BookFileDto> = parse(include_str!(
        "../../../tests/fixtures/ipc/book_file_list.json"
    ));
}

#[test]
fn book_groups_fixture_matches_dto() {
    let _: BookGroupsDto = parse(include_str!("../../../tests/fixtures/ipc/book_groups.json"));
}

#[test]
fn bookmark_fixture_matches_dto() {
    let _: Vec<BookmarkDto> = parse(include_str!(
        "../../../tests/fixtures/ipc/bookmark_list.json"
    ));
}

#[test]
fn highlight_fixture_matches_dto() {
    let _: Vec<HighlightDto> = parse(include_str!(
        "../../../tests/fixtures/ipc/highlight_list.json"
    ));
}

#[test]
fn excerpt_fixture_matches_dto() {
    let _: Vec<ExcerptDto> = parse(include_str!(
        "../../../tests/fixtures/ipc/excerpt_list.json"
    ));
}

#[test]
fn note_fixture_matches_dto() {
    let _: Vec<NoteDto> = parse(include_str!("../../../tests/fixtures/ipc/note_list.json"));
}

#[test]
fn tag_usage_fixture_matches_dto() {
    let _: Vec<TagUsageDto> = parse(include_str!(
        "../../../tests/fixtures/ipc/tag_usage_list.json"
    ));
}

#[test]
fn reader_note_fixture_matches_dto() {
    let _: Vec<ReaderNoteDto> = parse(include_str!(
        "../../../tests/fixtures/ipc/reader_note_list.json"
    ));
}

#[test]
fn term_highlight_fixture_matches_dto() {
    let _: Vec<TermHighlightDto> = parse(include_str!(
        "../../../tests/fixtures/ipc/term_highlight_list.json"
    ));
}

#[test]
fn content_color_settings_fixture_matches_dto() {
    let _: ContentColorSettingsDto = parse(include_str!(
        "../../../tests/fixtures/ipc/content_color_settings.json"
    ));
}

#[test]
fn settings_values_fixture_matches_dto() {
    let _: SettingsValuesDto = parse(include_str!(
        "../../../tests/fixtures/ipc/settings_values.json"
    ));
}

#[test]
fn appearance_background_fixture_matches_dto() {
    let _: AppearanceBackgroundDto = parse(include_str!(
        "../../../tests/fixtures/ipc/appearance_background.json"
    ));
}

#[test]
fn writer_background_fixture_matches_dto() {
    let _: WriterBackgroundDto = parse(include_str!(
        "../../../tests/fixtures/ipc/writer_background.json"
    ));
}

#[test]
fn document_folder_fixture_matches_dto() {
    let _: Vec<DocumentFolderDto> = parse(include_str!(
        "../../../tests/fixtures/ipc/document_folder_list.json"
    ));
}

#[test]
fn document_folder_delete_fixture_matches_dto() {
    let _: DocumentFolderDeleteDto = parse(include_str!(
        "../../../tests/fixtures/ipc/document_folder_delete.json"
    ));
}

#[test]
fn document_summary_fixture_matches_dto() {
    let _: Vec<DocumentSummaryDto> = parse(include_str!(
        "../../../tests/fixtures/ipc/document_summary_list.json"
    ));
}

#[test]
fn document_detail_fixture_matches_dto() {
    let _: DocumentDetailDto = parse(include_str!(
        "../../../tests/fixtures/ipc/document_detail.json"
    ));
}

#[test]
fn memo_summary_fixture_matches_dto() {
    let _: MemoListDto = parse(include_str!(
        "../../../tests/fixtures/ipc/memo_summary_list.json"
    ));
}

#[test]
fn memo_detail_fixture_matches_dto() {
    let _: MemoDetailDto = parse(include_str!("../../../tests/fixtures/ipc/memo_detail.json"));
}

#[test]
fn document_version_fixture_matches_dto() {
    let _: Vec<DocumentVersionSummaryDto> = parse(include_str!(
        "../../../tests/fixtures/ipc/document_version_list.json"
    ));
}

#[test]
fn document_asset_fixture_matches_dto() {
    let _: DocumentAssetDto = parse(include_str!(
        "../../../tests/fixtures/ipc/document_asset.json"
    ));
}

#[test]
fn markdown_file_fixture_matches_dto() {
    let _: MarkdownFileDto = parse(include_str!(
        "../../../tests/fixtures/ipc/markdown_file.json"
    ));
}

#[test]
fn markdown_export_result_fixture_matches_dto() {
    let _: MarkdownExportResultDto = parse(include_str!(
        "../../../tests/fixtures/ipc/markdown_export_result.json"
    ));
}
