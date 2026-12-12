use super::*;
use crate::infrastructure::database::pool::init_pool;
use uuid::Uuid;

async fn test_layout() -> (StorageLayout, SqlitePool) {
    let root = std::env::temp_dir().join(format!("ripple-backup-{}", Uuid::new_v4()));
    let storage = StorageLayout::create(&root).expect("layout");
    let pool = init_pool(&storage.database_dir.join("app.sqlite"))
        .await
        .expect("pool");
    (storage, pool)
}

#[tokio::test]
async fn creates_inspects_and_prepares_restore() {
    let (storage, pool) = test_layout().await;
    let sample = storage.library_dir.join("attachments").join("sample.txt");
    std::fs::create_dir_all(sample.parent().expect("parent")).expect("dir");
    std::fs::write(&sample, "原始正文").expect("write");

    let target = storage.root.join("backup.zip");
    let service = BackupService::new(&pool, &storage);
    let summary = service.create_backup(&target).await.expect("backup");
    assert!(target.is_file());
    assert!(summary.files >= 2);

    let inspection = service.inspect(&target).expect("inspect");
    assert_eq!(inspection.format_version, 1);
    assert!(inspection.files >= 2);
    assert!(inspection.bytes > 0);

    let preparation = service.prepare_restore(&target).expect("prepare");
    assert!(preparation.requires_restart);
    assert!(storage.root.join(PENDING_RESTORE_NAME).is_file());

    pool.close().await;
    let _ = std::fs::remove_dir_all(&storage.root);
}

#[tokio::test]
async fn applies_pending_restore_and_keeps_safety_copy() {
    let (storage, pool) = test_layout().await;
    let sample = storage.library_dir.join("attachments").join("sample.txt");
    std::fs::create_dir_all(sample.parent().expect("parent")).expect("dir");
    std::fs::write(&sample, "原始正文").expect("write");

    let target = storage.root.join("backup.zip");
    let service = BackupService::new(&pool, &storage);
    service.create_backup(&target).await.expect("backup");
    service.prepare_restore(&target).expect("prepare");

    std::fs::write(&sample, "被修改的正文").expect("modify");
    pool.close().await;

    let applied = apply_pending_restore(&storage)
        .expect("apply")
        .expect("applied");
    assert!(std::path::Path::new(&applied.safety_dir).is_dir());
    assert_eq!(
        std::fs::read_to_string(&sample).expect("read restored"),
        "原始正文"
    );
    assert!(!storage.root.join(PENDING_RESTORE_NAME).exists());

    let _ = std::fs::remove_dir_all(&storage.root);
}

#[tokio::test]
async fn backup_skips_fonts_and_restore_keeps_them() {
    let (storage, pool) = test_layout().await;
    let font = storage.library_dir.join("fonts").join("sample.ttf");
    std::fs::create_dir_all(font.parent().expect("parent")).expect("dir");
    std::fs::write(&font, b"font-bytes").expect("write font");

    let sample = storage.library_dir.join("attachments").join("sample.txt");
    std::fs::create_dir_all(sample.parent().expect("parent")).expect("dir");
    std::fs::write(&sample, "原始正文").expect("write");

    let target = storage.root.join("backup.zip");
    let service = BackupService::new(&pool, &storage);
    service.create_backup(&target).await.expect("backup");

    let file = File::open(&target).expect("open backup");
    let mut archive = ZipArchive::new(file).expect("zip");
    let names = (0..archive.len())
        .map(|index| archive.by_index(index).expect("entry").name().to_string())
        .collect::<Vec<_>>();
    assert!(names.iter().any(|name| name.starts_with("database/")));
    assert!(!names.iter().any(|name| name.contains("fonts/")));

    service.prepare_restore(&target).expect("prepare");
    pool.close().await;

    apply_pending_restore(&storage)
        .expect("apply")
        .expect("applied");
    assert!(font.is_file(), "restore should keep local fonts");

    let _ = std::fs::remove_dir_all(&storage.root);
}

#[tokio::test]
async fn auto_backups_rotate_to_retention() {
    let (storage, pool) = test_layout().await;
    let directory = storage.root.join("auto");
    std::fs::create_dir_all(&directory).expect("dir");

    let service = BackupService::new(&pool, &storage);
    service
        .create_auto_backup(&directory, 2)
        .await
        .expect("first");
    service
        .create_auto_backup(&directory, 2)
        .await
        .expect("second");
    service
        .create_auto_backup(&directory, 2)
        .await
        .expect("third");

    let files = std::fs::read_dir(&directory)
        .expect("read")
        .filter_map(|entry| entry.ok())
        .filter(|entry| {
            let name = entry.file_name().to_string_lossy().to_string();
            entry.file_type().is_ok_and(|kind| kind.is_file())
                && name.starts_with("ripple-auto-")
                && name.ends_with(".zip")
        })
        .count();

    assert_eq!(files, 2);

    pool.close().await;
    let _ = std::fs::remove_dir_all(&storage.root);
}

#[tokio::test]
async fn rejects_backup_target_inside_library() {
    let (storage, pool) = test_layout().await;
    let service = BackupService::new(&pool, &storage);
    let target = storage.library_dir.join("backup.zip");

    let error = service
        .create_backup(&target)
        .await
        .expect_err("invalid target");
    assert_eq!(error.code(), "BACKUP_FAILED");

    pool.close().await;
    let _ = std::fs::remove_dir_all(&storage.root);
}
