use std::path::Path;

use blake3::Hash;
use rusqlite::Connection;

#[derive(PartialEq, Eq)]
struct MigrationMetadata {
    hash: blake3::Hash,
    ordering: u32,
}

struct Migration {
    meta: MigrationMetadata,
    text: Box<str>,
}

pub fn prepare_database<P: AsRef<Path>>(
    path: P,
    connection: &Connection,
) -> Result<(), Box<dyn std::error::Error>> {
    connection.execute(
        "CREATE TABLE IF NOT EXISTS _db_migrations ( \
            hash BLOB NOT NULL, \
            ordering INTEGER NOT NULL \
        ) STRICT",
        (),
    )?;
    let mut remaining_file_migrations =
        list_file_migrations(path.as_ref())?.into_iter();
    let mut remaining_db_migrations =
        list_db_migrations(connection)?.into_iter();

    while let Some(db_migration) = remaining_db_migrations.next()
        && let Some(file_migration) = remaining_file_migrations.next()
    {
        if db_migration != file_migration.meta {
            return Err(format!(
                "hash of migration file with ordering {} does not \
                match recorded migration with ordering {}. it has probably \
                been changed.",
                file_migration.meta.ordering, db_migration.ordering
            )
            .into());
        }
    }
    if let Some(extra_migration) = remaining_db_migrations.next() {
        return Err(format!(
            "Extra migration found in database: {}",
            extra_migration.ordering
        )
        .into());
    }
    for migration in remaining_file_migrations {
        connection.execute_batch(&migration.text)?;
        connection.execute(
            "INSERT INTO _db_migrations (hash, ordering) VALUES (?1, ?2)",
            (migration.meta.hash.as_bytes(), migration.meta.ordering),
        )?;
    }
    Ok(())
}

fn list_db_migrations(
    connection: &Connection,
) -> rusqlite::Result<Box<[MigrationMetadata]>> {
    connection
        .prepare(
            "SELECT hash, ordering FROM _db_migrations ORDER BY ordering ASC",
        )?
        .query_map([], |v| {
            Ok(MigrationMetadata {
                hash: Hash::from_bytes(v.get(0)?),
                ordering: v.get(1)?,
            })
        })?
        .collect()
}

fn list_file_migrations(path: &Path) -> std::io::Result<Box<[Migration]>> {
    let mut migrations_directory = std::fs::read_dir(path)?;
    let mut output = Vec::new();
    while let Some(directory_entry) = migrations_directory.next() {
        let directory_entry = directory_entry?;

        let migration_contents =
            std::fs::read_to_string(directory_entry.path())?;
        let hash = blake3::hash(migration_contents.as_bytes());

        let ordering: u32 = directory_entry
            .path()
            .file_prefix()
            .ok_or_else(|| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidFilename,
                    "migration files must have a stem",
                )
            })?
            .to_str()
            .ok_or_else(|| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidFilename,
                    "migration files must have an integer (utf-8) stem",
                )
            })?
            .parse()
            .map_err(|_e| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidFilename,
                    "migration files must have an integer (0-9) stem",
                )
            })?;

        let migration = Migration {
            text: migration_contents.into(),
            meta: MigrationMetadata { hash, ordering },
        };
        output.push(migration);
    }
    output.sort_by(|a, b| a.meta.ordering.cmp(&b.meta.ordering));
    output.shrink_to_fit();
    Ok(output.into())
}
