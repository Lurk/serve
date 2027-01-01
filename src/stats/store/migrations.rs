//! Ordered schema migration list, applied by `Store::run_migrations`.

pub(super) const MIGRATIONS: &[(i64, &str)] = &[
    (
        1,
        r"
    CREATE TABLE stats_auth (
        id            INTEGER PRIMARY KEY CHECK (id = 1),
        password_hash TEXT    NOT NULL,
        created_at    INTEGER NOT NULL
    );
    CREATE TABLE sessions (
        token       TEXT    PRIMARY KEY,
        created_at  INTEGER NOT NULL,
        expires_at  INTEGER NOT NULL
    );
    CREATE INDEX idx_sessions_expires ON sessions(expires_at);
    ",
    ),
    (
        2,
        r"
        CREATE TABLE bucket_minute (
            ts            INTEGER NOT NULL,
            path          TEXT    NOT NULL,
            status_class  INTEGER NOT NULL,
            requests      INTEGER NOT NULL,
            bytes         INTEGER NOT NULL,
            PRIMARY KEY (ts, path, status_class)
        ) WITHOUT ROWID;
        CREATE INDEX idx_bm_ts ON bucket_minute(ts);

        CREATE TABLE bucket_hour (
            ts            INTEGER NOT NULL,
            path          TEXT    NOT NULL,
            status_class  INTEGER NOT NULL,
            requests      INTEGER NOT NULL,
            bytes         INTEGER NOT NULL,
            PRIMARY KEY (ts, path, status_class)
        ) WITHOUT ROWID;
        CREATE INDEX idx_bh_ts ON bucket_hour(ts);

        CREATE TABLE bucket_day (
            ts            INTEGER NOT NULL,
            path          TEXT    NOT NULL,
            status_class  INTEGER NOT NULL,
            requests      INTEGER NOT NULL,
            bytes         INTEGER NOT NULL,
            PRIMARY KEY (ts, path, status_class)
        ) WITHOUT ROWID;
        CREATE INDEX idx_bd_ts ON bucket_day(ts);
        ",
    ),
    (
        3,
        r"
        CREATE TABLE meta (
            key    TEXT NOT NULL PRIMARY KEY,
            value  TEXT NOT NULL
        );
        ",
    ),
    (
        4,
        r"
        -- top_assets filters by (status_class, ts >= ?) and GROUPs BY path. The
        -- existing PK (ts, path, status_class) forces a full range scan; this
        -- composite index lets SQLite seek directly to the matching slice.
        CREATE INDEX idx_bm_class_ts_path ON bucket_minute(status_class, ts, path);
        CREATE INDEX idx_bh_class_ts_path ON bucket_hour(status_class, ts, path);
        CREATE INDEX idx_bd_class_ts_path ON bucket_day(status_class, ts, path);
        ",
    ),
    (
        5,
        r"
        CREATE TABLE country_minute (
            ts            INTEGER NOT NULL,
            country       TEXT    NOT NULL,
            status_class  INTEGER NOT NULL,
            requests      INTEGER NOT NULL,
            bytes         INTEGER NOT NULL,
            PRIMARY KEY (ts, country, status_class)
        ) WITHOUT ROWID;
        CREATE INDEX idx_cm_ts ON country_minute(ts);

        CREATE TABLE country_hour (
            ts            INTEGER NOT NULL,
            country       TEXT    NOT NULL,
            status_class  INTEGER NOT NULL,
            requests      INTEGER NOT NULL,
            bytes         INTEGER NOT NULL,
            PRIMARY KEY (ts, country, status_class)
        ) WITHOUT ROWID;
        CREATE INDEX idx_ch_ts ON country_hour(ts);

        CREATE TABLE country_day (
            ts            INTEGER NOT NULL,
            country       TEXT    NOT NULL,
            status_class  INTEGER NOT NULL,
            requests      INTEGER NOT NULL,
            bytes         INTEGER NOT NULL,
            PRIMARY KEY (ts, country, status_class)
        ) WITHOUT ROWID;
        CREATE INDEX idx_cd_ts ON country_day(ts);
        ",
    ),
    (
        6,
        r"
        CREATE TABLE source_minute (
            ts            INTEGER NOT NULL,
            source        TEXT    NOT NULL,
            requests      INTEGER NOT NULL,
            not_modified  INTEGER NOT NULL,
            ttfb0  INTEGER NOT NULL DEFAULT 0, ttfb1  INTEGER NOT NULL DEFAULT 0,
            ttfb2  INTEGER NOT NULL DEFAULT 0, ttfb3  INTEGER NOT NULL DEFAULT 0,
            ttfb4  INTEGER NOT NULL DEFAULT 0, ttfb5  INTEGER NOT NULL DEFAULT 0,
            ttfb6  INTEGER NOT NULL DEFAULT 0, ttfb7  INTEGER NOT NULL DEFAULT 0,
            ttfb8  INTEGER NOT NULL DEFAULT 0, ttfb9  INTEGER NOT NULL DEFAULT 0,
            ttfb10 INTEGER NOT NULL DEFAULT 0, ttfb11 INTEGER NOT NULL DEFAULT 0,
            ttfb12 INTEGER NOT NULL DEFAULT 0,
            total0  INTEGER NOT NULL DEFAULT 0, total1  INTEGER NOT NULL DEFAULT 0,
            total2  INTEGER NOT NULL DEFAULT 0, total3  INTEGER NOT NULL DEFAULT 0,
            total4  INTEGER NOT NULL DEFAULT 0, total5  INTEGER NOT NULL DEFAULT 0,
            total6  INTEGER NOT NULL DEFAULT 0, total7  INTEGER NOT NULL DEFAULT 0,
            total8  INTEGER NOT NULL DEFAULT 0, total9  INTEGER NOT NULL DEFAULT 0,
            total10 INTEGER NOT NULL DEFAULT 0, total11 INTEGER NOT NULL DEFAULT 0,
            total12 INTEGER NOT NULL DEFAULT 0,
            PRIMARY KEY (ts, source)
        ) WITHOUT ROWID;
        CREATE INDEX idx_source_minute_ts ON source_minute(ts);

        CREATE TABLE source_hour (
            ts            INTEGER NOT NULL,
            source        TEXT    NOT NULL,
            requests      INTEGER NOT NULL,
            not_modified  INTEGER NOT NULL,
            ttfb0  INTEGER NOT NULL DEFAULT 0, ttfb1  INTEGER NOT NULL DEFAULT 0,
            ttfb2  INTEGER NOT NULL DEFAULT 0, ttfb3  INTEGER NOT NULL DEFAULT 0,
            ttfb4  INTEGER NOT NULL DEFAULT 0, ttfb5  INTEGER NOT NULL DEFAULT 0,
            ttfb6  INTEGER NOT NULL DEFAULT 0, ttfb7  INTEGER NOT NULL DEFAULT 0,
            ttfb8  INTEGER NOT NULL DEFAULT 0, ttfb9  INTEGER NOT NULL DEFAULT 0,
            ttfb10 INTEGER NOT NULL DEFAULT 0, ttfb11 INTEGER NOT NULL DEFAULT 0,
            ttfb12 INTEGER NOT NULL DEFAULT 0,
            total0  INTEGER NOT NULL DEFAULT 0, total1  INTEGER NOT NULL DEFAULT 0,
            total2  INTEGER NOT NULL DEFAULT 0, total3  INTEGER NOT NULL DEFAULT 0,
            total4  INTEGER NOT NULL DEFAULT 0, total5  INTEGER NOT NULL DEFAULT 0,
            total6  INTEGER NOT NULL DEFAULT 0, total7  INTEGER NOT NULL DEFAULT 0,
            total8  INTEGER NOT NULL DEFAULT 0, total9  INTEGER NOT NULL DEFAULT 0,
            total10 INTEGER NOT NULL DEFAULT 0, total11 INTEGER NOT NULL DEFAULT 0,
            total12 INTEGER NOT NULL DEFAULT 0,
            PRIMARY KEY (ts, source)
        ) WITHOUT ROWID;
        CREATE INDEX idx_source_hour_ts ON source_hour(ts);

        CREATE TABLE source_day (
            ts            INTEGER NOT NULL,
            source        TEXT    NOT NULL,
            requests      INTEGER NOT NULL,
            not_modified  INTEGER NOT NULL,
            ttfb0  INTEGER NOT NULL DEFAULT 0, ttfb1  INTEGER NOT NULL DEFAULT 0,
            ttfb2  INTEGER NOT NULL DEFAULT 0, ttfb3  INTEGER NOT NULL DEFAULT 0,
            ttfb4  INTEGER NOT NULL DEFAULT 0, ttfb5  INTEGER NOT NULL DEFAULT 0,
            ttfb6  INTEGER NOT NULL DEFAULT 0, ttfb7  INTEGER NOT NULL DEFAULT 0,
            ttfb8  INTEGER NOT NULL DEFAULT 0, ttfb9  INTEGER NOT NULL DEFAULT 0,
            ttfb10 INTEGER NOT NULL DEFAULT 0, ttfb11 INTEGER NOT NULL DEFAULT 0,
            ttfb12 INTEGER NOT NULL DEFAULT 0,
            total0  INTEGER NOT NULL DEFAULT 0, total1  INTEGER NOT NULL DEFAULT 0,
            total2  INTEGER NOT NULL DEFAULT 0, total3  INTEGER NOT NULL DEFAULT 0,
            total4  INTEGER NOT NULL DEFAULT 0, total5  INTEGER NOT NULL DEFAULT 0,
            total6  INTEGER NOT NULL DEFAULT 0, total7  INTEGER NOT NULL DEFAULT 0,
            total8  INTEGER NOT NULL DEFAULT 0, total9  INTEGER NOT NULL DEFAULT 0,
            total10 INTEGER NOT NULL DEFAULT 0, total11 INTEGER NOT NULL DEFAULT 0,
            total12 INTEGER NOT NULL DEFAULT 0,
            PRIMARY KEY (ts, source)
        ) WITHOUT ROWID;
        CREATE INDEX idx_source_day_ts ON source_day(ts);
        ",
    ),
    (
        7,
        r"
        -- Latency moved from 13 millisecond buckets to 18 microsecond ones, so
        -- existing columns change meaning. Old counts can't be split into the
        -- finer buckets; drop them and start over.
        DELETE FROM source_minute;
        ALTER TABLE source_minute ADD COLUMN ttfb13 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_minute ADD COLUMN ttfb14 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_minute ADD COLUMN ttfb15 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_minute ADD COLUMN ttfb16 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_minute ADD COLUMN ttfb17 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_minute ADD COLUMN total13 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_minute ADD COLUMN total14 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_minute ADD COLUMN total15 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_minute ADD COLUMN total16 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_minute ADD COLUMN total17 INTEGER NOT NULL DEFAULT 0;

        DELETE FROM source_hour;
        ALTER TABLE source_hour ADD COLUMN ttfb13 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_hour ADD COLUMN ttfb14 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_hour ADD COLUMN ttfb15 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_hour ADD COLUMN ttfb16 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_hour ADD COLUMN ttfb17 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_hour ADD COLUMN total13 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_hour ADD COLUMN total14 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_hour ADD COLUMN total15 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_hour ADD COLUMN total16 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_hour ADD COLUMN total17 INTEGER NOT NULL DEFAULT 0;

        DELETE FROM source_day;
        ALTER TABLE source_day ADD COLUMN ttfb13 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_day ADD COLUMN ttfb14 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_day ADD COLUMN ttfb15 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_day ADD COLUMN ttfb16 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_day ADD COLUMN ttfb17 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_day ADD COLUMN total13 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_day ADD COLUMN total14 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_day ADD COLUMN total15 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_day ADD COLUMN total16 INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE source_day ADD COLUMN total17 INTEGER NOT NULL DEFAULT 0;
        ",
    ),
];

#[cfg(test)]
mod tests {
    use super::MIGRATIONS;
    use crate::stats::latency::N_BUCKETS;
    use crate::stats::store::Store;
    use tempfile::tempdir;

    #[test]
    fn migration_1_creates_auth_tables() {
        let dir = tempdir().unwrap();
        let db = dir.path().join("stats.db");
        let store = Store::open(&db).unwrap();
        assert!(store.schema_version().unwrap() >= 1);
        for table in ["stats_auth", "sessions"] {
            let count: i64 = store
                .conn_for_test()
                .query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?1",
                    [table],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(count, 1, "missing table {table}");
        }
    }

    #[test]
    fn migration_2_creates_bucket_tables() {
        let dir = tempdir().unwrap();
        let db = dir.path().join("stats.db");
        let store = Store::open(&db).unwrap();
        assert!(store.schema_version().unwrap() >= 2);
        for table in ["bucket_minute", "bucket_hour", "bucket_day"] {
            let count: i64 = store
                .conn_for_test()
                .query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?1",
                    [table],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(count, 1, "missing table {table}");
        }
    }

    #[test]
    fn migration_3_creates_meta_table() {
        let dir = tempdir().unwrap();
        let db = dir.path().join("stats.db");
        let store = Store::open(&db).unwrap();
        assert!(store.schema_version().unwrap() >= 3);
        let count: i64 = store
            .conn_for_test()
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='meta'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn migration_4_creates_top_assets_indexes() {
        let dir = tempdir().unwrap();
        let db = dir.path().join("stats.db");
        let store = Store::open(&db).unwrap();
        assert!(store.schema_version().unwrap() >= 4);
        for name in [
            "idx_bm_class_ts_path",
            "idx_bh_class_ts_path",
            "idx_bd_class_ts_path",
        ] {
            let count: i64 = store
                .conn_for_test()
                .query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type='index' AND name=?1",
                    [name],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(count, 1, "missing index {name}");
        }
    }

    #[test]
    fn migration_v5_creates_country_tables() {
        let dir = tempdir().unwrap();
        let store = Store::open(&dir.path().join("s.db")).unwrap();
        assert!(store.schema_version().unwrap() >= 5);
        let conn = store.conn_for_test();
        for tbl in ["country_minute", "country_hour", "country_day"] {
            let n: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?1",
                    [tbl],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(n, 1, "missing table {tbl}");
        }
        drop(conn);
    }

    #[test]
    fn migration_7_resets_latency_and_keeps_traffic() {
        let dir = tempdir().unwrap();
        let db = dir.path().join("stats.db");

        let conn = rusqlite::Connection::open(&db).unwrap();
        conn.execute_batch("CREATE TABLE schema_migrations (version INTEGER PRIMARY KEY);")
            .unwrap();
        for (version, sql) in MIGRATIONS.iter().filter(|(v, _)| *v <= 6) {
            conn.execute_batch(sql).unwrap();
            conn.execute("INSERT INTO schema_migrations VALUES (?1)", [version])
                .unwrap();
        }
        conn.execute_batch(
            "INSERT INTO bucket_hour VALUES (3600, '/a', 2, 1, 10);
             INSERT INTO country_hour VALUES (3600, 'US', 2, 1, 10);
             INSERT INTO source_minute (ts, source, requests, not_modified) VALUES (60, 'local', 1, 0);
             INSERT INTO source_hour (ts, source, requests, not_modified) VALUES (3600, 'local', 1, 0);
             INSERT INTO source_day (ts, source, requests, not_modified) VALUES (0, 'local', 1, 0);",
        )
        .unwrap();
        drop(conn);

        let store = Store::open(&db).unwrap();
        assert_eq!(store.schema_version().unwrap(), 7);
        let conn = store.conn_for_test();
        let count = |tbl: &str| -> i64 {
            conn.query_row(&format!("SELECT COUNT(*) FROM {tbl}"), [], |r| r.get(0))
                .unwrap()
        };
        assert_eq!(count("bucket_hour"), 1);
        assert_eq!(count("country_hour"), 1);
        for tbl in ["source_minute", "source_hour", "source_day"] {
            assert_eq!(count(tbl), 0, "{tbl} not reset");
            for metric in ["ttfb", "total"] {
                let cols: i64 = conn
                    .query_row(
                        "SELECT COUNT(*) FROM pragma_table_info(?1) WHERE name GLOB ?2",
                        [tbl, &format!("{metric}[0-9]*")],
                        |r| r.get(0),
                    )
                    .unwrap();
                assert_eq!(usize::try_from(cols).unwrap(), N_BUCKETS, "{tbl}.{metric}");
            }
        }
    }

    #[test]
    fn migrations_are_idempotent() {
        let dir = tempdir().unwrap();
        let db = dir.path().join("stats.db");
        let v1 = Store::open(&db).unwrap().schema_version().unwrap();
        let v2 = Store::open(&db).unwrap().schema_version().unwrap();
        assert_eq!(v1, v2);
    }
}
